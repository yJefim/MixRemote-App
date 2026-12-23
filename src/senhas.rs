//! Senhas que o técnico mandou lembrar, cifradas pelo Windows para o usuário dele (DPAPI). Copiar os arquivos do
//! programa para outro computador, ou abri-los com outro usuário, não revela nada.
//! Ficam em uma opção à parte porque o campo original do RustDesk não aceita o tamanho do texto cifrado.
use hbb_common::config::PeerConfig;

const OPCAO: &str = "mix-senha";

/// Lê a configuração do computador, com a senha aberta só na memória.
pub fn ler(id: &str) -> PeerConfig {
    let mut c = PeerConfig::load(id);
    if let Some(x) = c.options.get(OPCAO).filter(|x| !x.is_empty()) {
        c.password = crate::decode64(x).ok().and_then(|b| cifra::abrir(&b)).unwrap_or_default();
    }
    c
}

/// Grava a configuração. A senha guardada do jeito antigo passa para o novo na primeira gravação.
pub fn gravar(c: &PeerConfig, id: &str) {
    let mut c = c.clone();
    c.options.remove(OPCAO);
    if !c.password.is_empty() {
        // Se o Windows não cifrar, a senha não é lembrada: melhor digitar de novo do que gravar aberta.
        if let Some(b) = cifra::fechar(&c.password) {
            c.options.insert(OPCAO.to_owned(), crate::encode64(b));
        }
        c.password.clear();
    }
    c.store(id);
}

pub fn esquecer(id: &str) {
    let mut c = PeerConfig::load(id);
    if c.options.remove(OPCAO).is_some() || !c.password.is_empty() {
        c.password.clear();
        c.store(id);
    }
}

/// Ao sair do MixRemote Técnico.
pub fn esquecer_todas() {
    for (id, _, _) in PeerConfig::peers(None) {
        esquecer(&id);
    }
}

#[cfg(windows)]
mod cifra {
    use winapi::um::{
        dpapi::{CryptProtectData, CryptUnprotectData, CRYPTPROTECT_UI_FORBIDDEN},
        winbase::LocalFree,
        wincrypt::DATA_BLOB,
    };

    fn passar(b: &[u8], fechar: bool) -> Option<Vec<u8>> {
        let mut entrada = DATA_BLOB { cbData: b.len() as _, pbData: b.as_ptr() as _ };
        let mut saida = DATA_BLOB { cbData: 0, pbData: std::ptr::null_mut() };
        let nada = std::ptr::null_mut();
        unsafe {
            let certo = if fechar {
                CryptProtectData(&mut entrada, std::ptr::null(), nada as _, nada, nada as _, CRYPTPROTECT_UI_FORBIDDEN, &mut saida)
            } else {
                CryptUnprotectData(&mut entrada, nada as _, nada as _, nada, nada as _, CRYPTPROTECT_UI_FORBIDDEN, &mut saida)
            };
            if certo == 0 || saida.pbData.is_null() {
                return None;
            }
            let r = std::slice::from_raw_parts(saida.pbData, saida.cbData as usize).to_vec();
            LocalFree(saida.pbData as _);
            Some(r)
        }
    }
    pub fn fechar(b: &[u8]) -> Option<Vec<u8>> {
        passar(b, true)
    }
    pub fn abrir(b: &[u8]) -> Option<Vec<u8>> {
        passar(b, false)
    }
}
/// O MixRemote só é distribuído para Windows.
#[cfg(not(windows))]
mod cifra {
    pub fn fechar(_: &[u8]) -> Option<Vec<u8>> {
        None
    }
    pub fn abrir(_: &[u8]) -> Option<Vec<u8>> {
        None
    }
}
