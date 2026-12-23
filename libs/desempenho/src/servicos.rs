//! Lista e muda serviços do Windows. Não executa comandos: só fala com o gerenciador de serviços.
use crate::essencial;
use serde_json::{json, Value};
use std::time::{Duration, Instant};
use windows::{
    core::{Error, HSTRING, PCWSTR, PWSTR},
    Win32::{
        Foundation::{ERROR_MORE_DATA, ERROR_SERVICE_ALREADY_RUNNING, ERROR_SERVICE_DISABLED, ERROR_SERVICE_DOES_NOT_EXIST, ERROR_SERVICE_NOT_ACTIVE, ERROR_ACCESS_DENIED},
        System::Services::*,
    },
};

/// Cada mudança de estado tem este prazo.
const PRAZO: Duration = Duration::from_secs(30);

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Acao { Iniciar, Parar, Reiniciar }

struct Alca(SC_HANDLE);
impl Drop for Alca {
    fn drop(&mut self) {
        unsafe { CloseServiceHandle(self.0) }.ok();
    }
}

fn explicar(e: Error) -> String {
    let e = e.code();
    for (codigo, texto) in [
        (ERROR_SERVICE_DISABLED, "O serviço está desativado no Windows."),
        (ERROR_SERVICE_DOES_NOT_EXIST, "Esse serviço não existe mais neste computador."),
        (ERROR_ACCESS_DENIED, "O Windows não permite mudar esse serviço."),
    ] {
        if e == codigo.to_hresult() {
            return texto.to_owned();
        }
    }
    let texto = e.message();
    if texto.is_empty() { format!("Erro {:#x} do Windows.", e.0) } else { texto }
}

fn gerenciador() -> Result<Alca, String> {
    unsafe { OpenSCManagerW(PCWSTR::null(), PCWSTR::null(), SC_MANAGER_CONNECT | SC_MANAGER_ENUMERATE_SERVICE) }.map(Alca).map_err(explicar)
}
fn abrir(g: &Alca, nome: &str, acesso: u32) -> Result<Alca, String> {
    unsafe { OpenServiceW(g.0, &HSTRING::from(nome), acesso) }.map(Alca).map_err(explicar)
}
fn texto(p: PWSTR) -> String {
    if p.is_null() { String::new() } else { unsafe { p.to_string() }.unwrap_or_default() }
}

pub fn listar() -> Result<Vec<Value>, String> {
    let g = gerenciador()?;
    // Alinhado em 8 bytes, como as estruturas pedem. O limite do Windows para esta chamada é 256 KB por vez.
    let mut b = vec![0u64; 32 * 1024];
    let mut onde = 0u32;
    let mut lista = Vec::new();
    loop {
        let (mut falta, mut n) = (0u32, 0u32);
        let bytes = unsafe { std::slice::from_raw_parts_mut(b.as_mut_ptr() as *mut u8, b.len() * 8) };
        let r = unsafe {
            EnumServicesStatusExW(g.0, SC_ENUM_PROCESS_INFO, SERVICE_WIN32, SERVICE_STATE_ALL, Some(bytes), &mut falta, &mut n, Some(&mut onde), PCWSTR::null())
        };
        // Só este erro quer dizer que há mais: outro, no meio, repetiria a página anterior para sempre.
        let mais = match r {
            Ok(()) => false,
            Err(e) if e.code() == ERROR_MORE_DATA.to_hresult() && n > 0 => true,
            Err(e) => return Err(explicar(e)),
        };
        let itens = unsafe { std::slice::from_raw_parts(b.as_ptr() as *const ENUM_SERVICE_STATUS_PROCESSW, n as usize) };
        for s in itens {
            let nome = texto(s.lpServiceName);
            let estado = match s.ServiceStatusProcess.dwCurrentState {
                SERVICE_RUNNING => "ligado",
                SERVICE_STOPPED => "parado",
                SERVICE_PAUSED => "pausado",
                _ => "mudando",
            };
            lista.push(json!({
                "titulo": texto(s.lpDisplayName),
                "estado": estado,
                "inicio": inicio(&g, &nome),
                "essencial": essencial(&nome) || (estado == "ligado" && s.ServiceStatusProcess.dwControlsAccepted & SERVICE_ACCEPT_STOP == 0),
                "nome": nome,
            }));
        }
        if !mais || onde == 0 {
            return Ok(lista);
        }
    }
}

fn inicio(g: &Alca, nome: &str) -> &'static str {
    let Ok(s) = abrir(g, nome, SERVICE_QUERY_CONFIG) else { return "" };
    let mut b = vec![0u64; 1024];
    let mut falta = 0;
    let c = b.as_mut_ptr() as *mut QUERY_SERVICE_CONFIGW;
    if unsafe { QueryServiceConfigW(s.0, Some(c), (b.len() * 8) as u32, &mut falta) }.is_err() {
        return "";
    }
    match unsafe { (*c).dwStartType } {
        SERVICE_AUTO_START => "automático",
        SERVICE_DEMAND_START => "manual",
        SERVICE_DISABLED => "desativado",
        _ => "",
    }
}

fn estado(s: &Alca) -> Result<SERVICE_STATUS_CURRENT_STATE, String> {
    let mut e = SERVICE_STATUS::default();
    unsafe { QueryServiceStatus(s.0, &mut e) }.map_err(explicar)?;
    Ok(e.dwCurrentState)
}
fn esperar(s: &Alca, alvo: SERVICE_STATUS_CURRENT_STATE) -> Result<(), String> {
    let fim = Instant::now() + PRAZO;
    let comeco = Instant::now();
    loop {
        let e = estado(s)?;
        if e == alvo {
            return Ok(());
        }
        // Tentou ligar e caiu.
        if alvo == SERVICE_RUNNING && e == SERVICE_STOPPED && comeco.elapsed() > Duration::from_secs(2) {
            return Err("O serviço ligou e parou logo em seguida.".to_owned());
        }
        if Instant::now() > fim {
            return Err("O serviço não respondeu em 30 segundos.".to_owned());
        }
        std::thread::sleep(Duration::from_millis(250));
    }
}

/// Nomes dos serviços ligados que dependem deste, na ordem em que devem parar.
fn dependentes(s: &Alca) -> Result<Vec<String>, String> {
    let mut b = vec![0u64; 8 * 1024];
    let (mut falta, mut n) = (0, 0);
    let p = b.as_mut_ptr() as *mut ENUM_SERVICE_STATUSW;
    unsafe { EnumDependentServicesW(s.0, SERVICE_ACTIVE, Some(p), (b.len() * 8) as u32, &mut falta, &mut n) }.map_err(explicar)?;
    Ok(unsafe { std::slice::from_raw_parts(p as *const ENUM_SERVICE_STATUSW, n as usize) }.iter().map(|x| texto(x.lpServiceName)).collect())
}

fn parar(g: &Alca, nome: &str) -> Result<(), String> {
    let s = abrir(g, nome, SERVICE_STOP | SERVICE_QUERY_STATUS)?;
    if estado(&s)? == SERVICE_STOPPED {
        return Ok(());
    }
    let mut e = SERVICE_STATUS::default();
    match unsafe { ControlService(s.0, SERVICE_CONTROL_STOP, &mut e) } {
        Err(e) if e.code() != ERROR_SERVICE_NOT_ACTIVE.to_hresult() => return Err(explicar(e)),
        _ => {}
    }
    esperar(&s, SERVICE_STOPPED)
}
/// Parou ou ainda vai parar: a ordem foi aceita, mesmo que o prazo tenha acabado.
fn parando(g: &Alca, nome: &str) -> bool {
    abrir(g, nome, SERVICE_QUERY_STATUS).and_then(|s| estado(&s)).is_ok_and(|e| e == SERVICE_STOPPED || e == SERVICE_STOP_PENDING)
}
fn iniciar(g: &Alca, nome: &str) -> Result<(), String> {
    let s = abrir(g, nome, SERVICE_START | SERVICE_QUERY_STATUS)?;
    if estado(&s)? == SERVICE_STOP_PENDING {
        esperar(&s, SERVICE_STOPPED)?;
    }
    match unsafe { StartServiceW(s.0, None) } {
        Err(e) if e.code() != ERROR_SERVICE_ALREADY_RUNNING.to_hresult() => return Err(explicar(e)),
        _ => {}
    }
    esperar(&s, SERVICE_RUNNING)
}

/// Devolve os outros serviços que também foram parados (e religados, ao reiniciar).
pub fn mudar(nome: &str, acao: Acao) -> Result<Vec<String>, String> {
    // O Windows leria o nome só até o zero, e a lista de essenciais compararia o texto inteiro.
    if nome.contains('\0') {
        return Err("Nome de serviço inválido.".to_owned());
    }
    let g = gerenciador()?;
    if acao == Acao::Iniciar {
        return iniciar(&g, nome).map(|_| Vec::new());
    }
    let outros = dependentes(&abrir(&g, nome, SERVICE_ENUMERATE_DEPENDENTS | SERVICE_QUERY_STATUS)?)?;
    if let Some(x) = std::iter::once(nome).chain(outros.iter().map(String::as_str)).find(|x| essencial(x)) {
        return Err(format!("{x} é essencial para o Windows ou para o acesso remoto e não pode ser parado."));
    }
    if acao == Acao::Reiniciar {
        if let Some(x) = std::iter::once(nome).chain(outros.iter().map(String::as_str)).find(|x| inicio(&g, x) == "desativado") {
            return Err(format!("{x} está desativado no Windows: ele pararia e não ligaria de novo."));
        }
    }
    let mut parados = Vec::new();
    let mut erros = Vec::new();
    for x in outros.iter().map(String::as_str).chain([nome]) {
        match parar(&g, x) {
            Ok(()) => parados.push(x.to_owned()),
            Err(e) => {
                let vai_parar = parando(&g, x);
                if vai_parar && acao == Acao::Parar && x == nome {
                    return Err(format!("{x} recebeu a ordem e ainda está parando. Confira daqui a um minuto."));
                }
                erros.push(format!("{x}: {e}"));
                if vai_parar {
                    parados.push(x.to_owned());
                }
                break;
            }
        }
    }
    // Ao reiniciar, ou se algo falhou no meio, o que parou volta a ligar.
    if acao == Acao::Reiniciar || !erros.is_empty() {
        for x in parados.iter().rev() {
            if let Err(e) = iniciar(&g, x) {
                erros.push(format!("{x} parou e não ligou de novo: {e}"));
            }
        }
        if erros.len() == 1 && !parados.is_empty() && !erros[0].contains("não ligou de novo") {
            erros.push("O que parou voltou a ligar.".to_owned());
        }
    }
    if erros.is_empty() { Ok(outros) } else { Err(erros.join(" ")) }
}
