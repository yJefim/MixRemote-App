//! Ponte entre o RustDesk e o módulo `libs/mixremote`.
//! O código original chama este arquivo em poucos pontos, todos marcados com `crate::mixremote`.
use ::mixremote::{
    agente::{Agente, Rustdesk},
    bilhete::{self, Cofre},
    endereco::Portal,
    senha::Senha,
    termo, Zeroize, CLIENTE, TECNICO,
};
use base::config::keys;
use hbb_common::{
    allow_err,
    config::{self, Config},
    lazy_static, log, password_security, tokio,
};
use serde_json::{json, Value};
use std::{
    collections::HashMap,
    path::PathBuf,
    sync::{Mutex, OnceLock},
};

pub use ::mixremote::{NOME, TIPO_DE_LINK};

pub const ACESSO_NAO_LIBERADO: &str = "Acesso não liberado. Abra o computador pelo portal.";
const PREFIXO: &str = "mixremote-";
const IDENTIDADE: &str = "mixremote.json";

static AGENTE: OnceLock<Agente<Ponte>> = OnceLock::new();
lazy_static::lazy_static! {
    static ref COFRE: Cofre = Default::default();
    /// Número do RustDesk -> (computador, empresa), para a barra da sessão.
    static ref SESSOES: Mutex<HashMap<String, (String, String)>> = Default::default();
}

/// Aplica a configuração fixa do programa. Substitui o `custom.txt` do RustDesk, que é ignorado.
pub fn configurar() {
    use config::{
        APP_NAME, BUILTIN_SETTINGS, DEFAULT_LOCAL_SETTINGS, EXE_RENDEZVOUS_SERVER, HARD_SETTINGS,
        OVERWRITE_LOCAL_SETTINGS, OVERWRITE_SETTINGS,
    };
    *APP_NAME.write().unwrap() = ::mixremote::NOME_INTERNO.to_owned();
    // Tem prioridade sobre qualquer opção: o servidor público nunca é usado.
    *EXE_RENDEZVOUS_SERVER.write().unwrap() = ::mixremote::HBBS.to_owned();

    let por = |mapa: &std::sync::RwLock<HashMap<String, String>>, itens: &[(&str, &str)]| {
        let mut m = mapa.write().unwrap();
        for (k, v) in itens {
            m.insert(k.to_string(), v.to_string());
        }
    };
    por(
        &HARD_SETTINGS,
        &[
            // O cliente só recebe conexões; o técnico só as inicia.
            ("conn-type", if CLIENTE { "incoming" } else { "outgoing" }),
            ("disable-ab", "Y"),
            ("disable-account", "Y"),
            ("disable-settings", if CLIENTE { "Y" } else { "N" }),
        ],
    );
    // Valores que nem a pessoa, nem a linha de comando, nem outro programa conseguem mudar.
    por(
        &OVERWRITE_SETTINGS,
        &[
            (keys::OPTION_CUSTOM_RENDEZVOUS_SERVER, ::mixremote::HBBS),
            (keys::OPTION_KEY, ::mixremote::CHAVE_HBBS),
            (keys::OPTION_RELAY_SERVER, ""),
            (keys::OPTION_API_SERVER, ""),
            (keys::OPTION_VERIFICATION_METHOD, "use-temporary-password"),
            (keys::OPTION_APPROVE_MODE, "password"),
            (keys::OPTION_ACCESS_MODE, "custom"),
            ("allow-hide-cm", "N"),
            (keys::OPTION_ENABLE_RECORD_SESSION, "N"),
            (keys::OPTION_ALLOW_AUTO_RECORD_INCOMING, "N"),
            (keys::OPTION_ENABLE_PRIVACY_MODE, "N"),
            (keys::OPTION_ENABLE_BLOCK_INPUT, "N"),
            (keys::OPTION_ENABLE_AUDIO, "N"),
            (keys::OPTION_ENABLE_CAMERA, "N"),
            (keys::OPTION_ENABLE_TERMINAL, "N"),
            (keys::OPTION_ENABLE_TUNNEL, "N"),
            (keys::OPTION_ENABLE_REMOTE_RESTART, "N"),
            (keys::OPTION_ENABLE_REMOTE_PRINTER, "N"),
            (keys::OPTION_ENABLE_LAN_DISCOVERY, "N"),
            (config::keys::OPTION_DIRECT_SERVER, "N"),
            (keys::OPTION_ALLOW_REMOTE_CONFIG_MODIFICATION, "N"),
            (keys::OPTION_ENABLE_TRUSTED_DEVICES, "N"),
            (keys::OPTION_ALLOW_AUTO_UPDATE, "N"),
            (config::keys::OPTION_ALLOW_INSECURE_TLS_FALLBACK, "N"),
            ("stop-service", ""),
        ],
    );
    por(
        &OVERWRITE_LOCAL_SETTINGS,
        &[
            (keys::OPTION_ENABLE_CHECK_UPDATE, "N"),
            (keys::OPTION_ALLOW_AUTO_UPDATE, "N"),
            (keys::OPTION_ALLOW_AUTO_RECORD_OUTGOING, "N"),
            (keys::OPTION_HIDE_RECORDING_BUTTON, "Y"),
            // O técnico não pode mexer no aviso de conexão pela tela remota.
            (keys::OPTION_ALLOW_REMOTE_CM_MODIFICATION, "N"),
            // Usaria servidores STUN de terceiros.
            (keys::OPTION_ENABLE_WEBRTC, "N"),
        ],
    );
    por(
        &DEFAULT_LOCAL_SETTINGS,
        &[
            // Sem hbbr, a ligação direta precisa de todas as chances.
            (keys::OPTION_ENABLE_UDP_PUNCH, "Y"),
            (keys::OPTION_ENABLE_IPV6_PUNCH, "Y"),
        ],
    );
    por(
        &BUILTIN_SETTINGS,
        &[
            // Sem servidor de API: nada de envio de dados do computador nem de auditoria do RustDesk Pro.
            (config::keys::OPTION_REGISTER_DEVICE, "N"),
            (config::keys::OPTION_DISABLE_CHANGE_PERMANENT_PASSWORD, "Y"),
            (config::keys::OPTION_DISABLE_CHANGE_ID, "Y"),
            (keys::OPTION_ALLOW_LOGON_SCREEN_PASSWORD, "N"),
            (keys::OPTION_ALLOW_COMMAND_LINE_SETTINGS_WHEN_SETTINGS_DISABLED, "N"),
            (keys::OPTION_ALLOW_DEEP_LINK_PASSWORD, "N"),
            (keys::OPTION_ALLOW_DEEP_LINK_SERVER_SETTINGS, "N"),
            (keys::OPTION_HIDE_STOP_SERVICE, "Y"),
            (keys::OPTION_HIDE_SECURITY_SETTINGS, "Y"),
            (keys::OPTION_HIDE_NETWORK_SETTINGS, "Y"),
            (keys::OPTION_HIDE_SERVER_SETTINGS, "Y"),
            (keys::OPTION_HIDE_WEBSOCKET_SETTINGS, "Y"),
            (keys::OPTION_HIDE_REMOTE_PRINTER_SETTINGS, "Y"),
            (keys::OPTION_HIDE_VIEW_CAMERA_MENU, "Y"),
            (keys::OPTION_HIDE_TERMINAL_MENU, "Y"),
            (keys::OPTION_HIDE_TCP_TUNNELING_MENU, "Y"),
            (keys::OPTION_HIDE_TOOLBAR_VIEW_CAMERA, "Y"),
            (keys::OPTION_HIDE_TOOLBAR_TERMINAL, "Y"),
            (keys::OPTION_HIDE_TOOLBAR_TCP_TUNNELING, "Y"),
            (keys::OPTION_HIDE_TOOLBAR_SWITCH_SIDES, "Y"),
            (keys::OPTION_HIDE_TOOLBAR_VOICE_CALL, "Y"),
            (keys::OPTION_HIDE_TOOLBAR_OS_PASSWORD, "Y"),
        ],
    );
}

/// Vale mesmo que o hbbs mande permissões diferentes ou que alguém mude a opção na memória.
pub fn permissao_proibida(opcao: &str) -> bool {
    [
        keys::OPTION_ENABLE_RECORD_SESSION,
        keys::OPTION_ENABLE_PRIVACY_MODE,
        keys::OPTION_ENABLE_BLOCK_INPUT,
        keys::OPTION_ENABLE_AUDIO,
        keys::OPTION_ENABLE_CAMERA,
        keys::OPTION_ENABLE_TERMINAL,
        keys::OPTION_ENABLE_TUNNEL,
        keys::OPTION_ENABLE_REMOTE_RESTART,
        keys::OPTION_ENABLE_REMOTE_PRINTER,
    ]
    .contains(&opcao)
}

/// Nomes usados pela janela de conexões para ligar permissões durante o acesso.
pub fn troca_proibida(nome: &str, ligar: bool) -> bool {
    ligar && ["audio", "recording", "privacy_mode", "block_input", "restart"].contains(&nome)
}

// ---------------------------------------------------------------- cliente

struct Ponte;

impl Rustdesk for Ponte {
    fn id(&self) -> String {
        Config::get_id()
    }

    fn definir_senha(&self, senha: Option<&Senha>) {
        // Vazia, o RustDesk recusa qualquer senha.
        let mut atual = password_security::TEMPORARY_PASSWORD.write().unwrap();
        atual.zeroize();
        if let Some(s) = senha {
            atual.push_str(s.expor());
        }
    }

    fn derrubar(&self, conexoes: Vec<i32>) {
        crate::hbbs_http::sync::disconnect(conexoes);
    }
}

fn caminho_da_identidade() -> PathBuf {
    // No serviço do Windows: ServiceProfiles\LocalService\AppData\Roaming\MixRemoteCliente\config.
    Config::path(IDENTIDADE)
}

/// Comando do desinstalador. A pasta é a mesma de `caminho_da_identidade`, vista de fora do serviço.
#[cfg(windows)]
pub fn comando_apagar_identidade() -> String {
    let arquivo = format!(
        "%windir%\\ServiceProfiles\\LocalService\\AppData\\Roaming\\{}\\config\\{IDENTIDADE}",
        ::mixremote::NOME_INTERNO
    );
    format!("if exist \"{arquivo}\" del /f /q \"{arquivo}\"")
}

/// Só o serviço instalado fala com o portal. O programa aberto sem instalar não recebe conexões.
pub fn iniciar_agente() {
    if !CLIENTE || !crate::is_server() {
        return;
    }
    match Portal::novo(::mixremote::PORTAL) {
        Ok(portal) => {
            AGENTE.get_or_init(|| Agente::iniciar(portal, caminho_da_identidade(), Ponte));
        }
        Err(e) => log::error!("MixRemote: {e:#}"),
    }
}

/// Substitui o sorteio de senha do RustDesk: senha nova só existe quando o portal pede.
pub fn update_temporary_password() {
    Ponte.definir_senha(None);
}

pub fn aceita_conexao() -> bool {
    AGENTE.get().map_or(false, |a| a.aceita_conexao())
}

/// Último portão antes de a conexão ser aceita, qualquer que tenha sido o caminho até aqui.
pub fn autorizar(sessao: &str, conexao: i32) -> bool {
    AGENTE.get().and_then(|a| a.autorizar(sessao, conexao)).is_some()
}

/// Nome confirmado pelo portal. O que o programa do técnico informa não é usado.
pub fn nome_do_tecnico(conexao: i32) -> Option<String> {
    AGENTE.get().and_then(|a| a.tecnico_da_conexao(conexao))
}

pub fn conexao_fechada(conexao: i32) {
    if let Some(a) = AGENTE.get() {
        a.conexao_fechada(conexao);
    }
}

pub fn sessao_finalizada(sessao: &str) {
    if let Some(a) = AGENTE.get() {
        a.sessao_finalizada(sessao);
    }
}

/// A pessoa clicou em encerrar: termina tela, arquivos e reconexões do mesmo pedido.
pub fn encerrado_pela_pessoa(conexao: i32) {
    if let Some(a) = AGENTE.get() {
        a.encerrar_da_conexao(conexao);
    }
}

// ---- conversa entre a janela e o serviço, pelo canal local do RustDesk ----

pub fn e_canal(nome: &str) -> bool {
    nome.starts_with(PREFIXO)
}

pub fn ipc_ler(nome: &str) -> Option<String> {
    if nome != "mixremote-estado" {
        return None;
    }
    let a = AGENTE.get()?;
    let e = a.estado();
    let v = json!({
        "autorizado": e.autorizado,
        "online": e.online,
        "ocupado": e.ocupado,
        "empresa": e.empresa,
        "erro": e.erro,
        "id": Config::get_id(),
        "tecnicos": a.tecnicos(),
    });
    Some(v.to_string())
}

pub fn ipc_gravar(nome: &str, valor: &str) {
    let Some(a) = AGENTE.get() else { return };
    match nome {
        "mixremote-cadastrar" => {
            let v: Value = serde_json::from_str(valor).unwrap_or_default();
            // A versão do termo aceito precisa ser a deste programa.
            if v["termo"].as_str() != Some(termo::VERSAO) {
                log::error!("MixRemote: cadastro sem o aceite do termo atual");
                return;
            }
            let campo = |n: &str, m: usize| v[n].as_str().unwrap_or_default().trim().chars().take(m).collect::<String>();
            a.cadastrar(campo("codigo", 40), campo("usuario", 60));
        }
        "mixremote-revogar" => a.revogar(),
        _ => {}
    }
}

// ---------------------------------------------------------------- interface

/// `mainGetCommon` e `mainGetCommonSync` do Flutter. `None`: a chave não é nossa.
pub fn ler(chave: &str) -> Option<String> {
    let chave = chave.strip_prefix(PREFIXO)?;
    if let Some(link) = chave.strip_prefix("bilhete:") {
        return Some(match trocar_bilhete(link) {
            Ok(v) => v.to_string(),
            Err(e) => json!({ "erro": e.to_string() }).to_string(),
        });
    }
    if let Some(id) = chave.strip_prefix("sessao:") {
        let (computador, empresa) = SESSOES.lock().unwrap().get(id).cloned().unwrap_or_default();
        return Some(json!({ "computador": computador, "empresa": empresa }).to_string());
    }
    Some(match chave {
        "info" => json!({
            "variante": ::mixremote::VARIANTE,
            "nome": NOME,
            "portal": ::mixremote::PORTAL,
            "codigoFonte": ::mixremote::CODIGO_FONTE,
            "termo": termo::TEXTO,
            "termoVersao": termo::VERSAO,
        })
        .to_string(),
        "estado" => crate::ipc::get_config("mixremote-estado").ok().flatten().unwrap_or_default(),
        _ => String::new(),
    })
}

/// `mainSetCommon` do Flutter. Falso: a chave não é nossa.
pub fn gravar(chave: &str, valor: &str) -> bool {
    match chave {
        "mixremote-cadastrar" => {
            let pedido = json!({ "codigo": valor, "usuario": crate::username(), "termo": termo::VERSAO });
            allow_err!(crate::ipc::set_config(chave, pedido.to_string()));
        }
        "mixremote-revogar" => {
            allow_err!(crate::ipc::set_config(chave, String::new()));
        }
        _ => return chave.starts_with(PREFIXO),
    }
    true
}

// ---------------------------------------------------------------- técnico

#[tokio::main(flavor = "current_thread")]
async fn trocar_bilhete(link: &str) -> hbb_common::anyhow::Result<Value> {
    if !TECNICO {
        hbb_common::bail!("Este programa não inicia conexões");
    }
    let b = bilhete::extrair(link)?;
    let a = bilhete::trocar(&Portal::novo(::mixremote::PORTAL)?, &b).await?;
    let r = COFRE.guardar(a.senha)?;
    SESSOES.lock().unwrap().insert(a.rustdesk_id.clone(), (a.computador, a.empresa));
    Ok(json!({ "id": a.rustdesk_id, "ref": r }))
}

/// A interface só conhece a referência; a senha aparece aqui, na hora de abrir a sessão.
pub fn resolver_senha(referencia: String) -> String {
    COFRE.retirar(&referencia).map(|s| s.expor().to_owned()).unwrap_or_default()
}

#[cfg(test)]
mod testes {
    use super::*;

    /// Muda configurações globais do processo: rode separado, com
    /// `cargo test --lib mixremote -- --ignored --test-threads=1`.
    #[test]
    #[ignore]
    fn configuracao_fixa() {
        // Alguém tenta afrouxar a configuração antes e depois.
        for (k, v) in [("allow-hide-cm", "Y"), ("custom-rendezvous-server", "outro.exemplo.invalid"), ("access-mode", "full")] {
            Config::set_option(k.into(), v.into());
        }
        configurar();
        for (k, v) in [
            ("custom-rendezvous-server", "outro.exemplo.invalid"),
            ("verification-method", "use-permanent-password"),
            ("approve-mode", "click"),
            ("api-server", "https://outro.exemplo.invalid"),
            ("direct-server", "Y"),
        ] {
            Config::set_option(k.into(), v.into());
        }
        assert_eq!(Config::get_rendezvous_servers(), [::mixremote::HBBS]);
        assert!(Config::get_rendezvous_server().starts_with(::mixremote::HBBS));
        assert_eq!(Config::get_option("key"), ::mixremote::CHAVE_HBBS);
        assert_eq!(crate::get_api_server("".into(), "".into()), "");
        assert_eq!(crate::get_audit_server("".into(), "".into(), "conn".into()), "");
        assert!(!Config::get_bool_option("direct-server"));
        assert!(!Config::get_bool_option("enable-lan-discovery"));

        // Só senha de uso único, e o aviso nunca se esconde.
        assert!(!password_security::hide_cm());
        assert!(!password_security::permanent_enabled());
        assert_eq!(password_security::approve_mode(), password_security::ApproveMode::Password);
        assert!(!Config::set_permanent_password("nao-pode-1"));

        assert_eq!((config::is_incoming_only(), config::is_outgoing_only()), (CLIENTE, TECNICO));
        assert_eq!(crate::get_uri_prefix(), if CLIENTE { "mixremotecliente://" } else { "mixremote://" });
        assert!(crate::is_custom_client());
        assert!(crate::common::do_check_software_update().is_err());
        assert!(!crate::get_webrtc_enabled());
        assert!(crate::get_udp_punch_enabled() && crate::get_ipv6_punch_enabled());

        for p in ["enable-record-session", "enable-privacy-mode", "enable-block-input", "enable-terminal", "enable-camera"] {
            assert!(!crate::Connection::is_permission_enabled_locally(p), "{p}");
        }
        assert!(crate::Connection::is_permission_enabled_locally("enable-keyboard"));
        assert!(crate::Connection::is_permission_enabled_locally("enable-file-transfer"));

        // Sem agente e sem pedido, nada entra; a senha vazia é recusada pelo RustDesk.
        assert!(!aceita_conexao() && !autorizar("s", 1));
        update_temporary_password();
        assert_eq!(password_security::temporary_password(), "");
        assert_eq!(resolver_senha("senha-digitada".into()), "");
        assert_eq!(serde_json::from_str::<Value>(&ler("mixremote-info").unwrap()).unwrap()["variante"], ::mixremote::VARIANTE);
        assert!(ler("is-printer-installed").is_none() && !gravar("install-printer", ""));
        let r = ler("mixremote-bilhete:mixremote://123?password=x").unwrap();
        assert!(r.contains("erro") && !r.contains("password"));
    }
}
