//! Marca e configuração fixa do MixRemote. Aqui fica a diferença de comportamento em relação ao RustDesk.
//! Chamado no começo de `load_custom_client`, antes de qualquer leitura de configuração.
use base::config::keys;
use hbb_common::{config::{
    keys::OPTION_DIRECT_SERVER, Config, APP_NAME, BUILTIN_SETTINGS, DEFAULT_LOCAL_SETTINGS, DEFAULT_SETTINGS, HARD_SETTINGS, OVERWRITE_SETTINGS,
}, tokio};

/// `tecnico` só inicia conexões; `cliente` só recebe.
const VARIANTE: &str = env!("MIXREMOTE_VARIANTE", "defina MIXREMOTE_VARIANTE=tecnico ou cliente");
/// Servidor próprio. Sem ele, vale o que estiver em Configurações > Rede.
const HBBS: Option<&str> = option_env!("MIXREMOTE_HBBS");
const CHAVE_HBBS: Option<&str> = option_env!("MIXREMOTE_CHAVE_HBBS");
/// O nosso painel não muda opções do Cliente. Como a resposta dele chega sem criptografia,
/// quem se passasse por ele poderia afrouxar as permissões.
pub const PAINEL_MUDA_OPCOES: bool = false;

pub fn configurar() {
    let cliente = VARIANTE == "cliente";
    // Também é o nome da pasta, do serviço e do executável: sem espaço nem acento.
    let nome = if cliente { "MixRemoteCliente" } else { "MixRemoteTecnico" };
    *APP_NAME.write().unwrap() = nome.to_owned();
    let tipo = if cliente { "incoming" } else { "outgoing" };
    HARD_SETTINGS.write().unwrap().insert("conn-type".to_owned(), tipo.to_owned());

    let hbbs = HBBS.unwrap_or_default();
    // Valores iniciais, que podem ser mudados nas configurações.
    let mut iniciais = vec![
        (keys::OPTION_CUSTOM_RENDEZVOUS_SERVER, hbbs),
        (keys::OPTION_KEY, CHAVE_HBBS.unwrap_or_default()),
        // A senha basta: o aceite é dado na instalação.
        (keys::OPTION_APPROVE_MODE, "password"),
    ];
    if cliente && hbbs.is_empty() {
        // Enquanto não há servidor próprio, permite conectar pelo endereço IP na mesma rede.
        iniciais.push((OPTION_DIRECT_SERVER, "Y"));
    }
    let mut mapa = DEFAULT_SETTINGS.write().unwrap();
    for (k, v) in iniciais.into_iter().filter(|(_, v)| !v.is_empty()) {
        mapa.insert(k.to_owned(), v.to_owned());
    }
    drop(mapa);
    // As telas da Mix Solução são claras; o resto do programa acompanha.
    DEFAULT_LOCAL_SETTINGS.write().unwrap().insert("theme".to_owned(), "light".to_owned());

    let mut fixos = OVERWRITE_SETTINGS.write().unwrap();
    for k in [
        // Decisão da empresa: a tela do cliente não é gravada e o aviso de conexão não se esconde.
        keys::OPTION_ENABLE_RECORD_SESSION,
        keys::OPTION_ALLOW_AUTO_RECORD_INCOMING,
        "allow-hide-cm",
        // Baixaria e executaria o RustDesk original.
        keys::OPTION_ALLOW_AUTO_UPDATE,
        // Fora do atendimento da Mix Solução: menos portas para quem descobrir uma senha.
        keys::OPTION_ENABLE_TERMINAL,
        keys::OPTION_ENABLE_TUNNEL,
        keys::OPTION_ENABLE_CAMERA,
        keys::OPTION_ENABLE_REMOTE_PRINTER,
        // Responderia ID, nome e usuário do computador a qualquer um da rede.
        keys::OPTION_ENABLE_LAN_DISCOVERY,
    ] {
        fixos.insert(k.to_owned(), "N".to_owned());
    }
    drop(fixos);
    // O Técnico não oferece o que o Cliente recusa, nem deixa o cliente controlar o computador do técnico.
    let mut internos = BUILTIN_SETTINGS.write().unwrap();
    for k in [
        keys::OPTION_HIDE_TOOLBAR_VIEW_CAMERA,
        keys::OPTION_HIDE_TOOLBAR_TERMINAL,
        keys::OPTION_HIDE_TOOLBAR_TCP_TUNNELING,
        keys::OPTION_HIDE_TOOLBAR_SWITCH_SIDES,
    ] {
        internos.insert(k.to_owned(), "Y".to_owned());
    }
}

/// O acesso pelo IP não tem criptografia: só vale enquanto não há servidor próprio.
pub fn tem_servidor() -> bool {
    let escolhido = Config::get_option(keys::OPTION_CUSTOM_RENDEZVOUS_SERVER);
    !crate::common::get_custom_rendezvous_server(escolhido).is_empty()
}

/// Envia um pedido cifrado ao painel. Sem servidor próprio configurado, nada sai daqui.
#[tokio::main(flavor = "current_thread")]
pub async fn pedir_ao_painel(pedido: &str) -> hbb_common::ResultType<String> {
    use hbb_common::{anyhow::anyhow, base64::Engine as _};
    let base = crate::ui_interface::get_api_server();
    if base.is_empty() || crate::is_public(&base) {
        return Err(anyhow!("sem servidor configurado"));
    }
    let b64 = hbb_common::base64::engine::general_purpose::STANDARD;
    let chave = b64.decode(crate::common::get_key(false).await.trim())?;
    let conteudo = serde_json::from_str(pedido)?;
    let p = crate::cofre::fechar(&chave, &conteudo).ok_or_else(|| anyhow!("chave do servidor inválida"))?;
    let r = crate::post_request(format!("{base}/tec/pedido"), b64.encode(&p.corpo), "").await?;
    let v = p.abrir(&b64.decode(r.trim())?).ok_or_else(|| anyhow!("a resposta não veio do nosso servidor"))?;
    Ok(v.to_string())
}

/// Processador, memória e discos, para o painel. Vazio no Técnico e quando não há medida nova.
/// Mede em outra linha de execução: um disco com defeito não pode atrasar o aviso de que o computador está ligado.
pub fn desempenho() -> Option<serde_json::Value> {
    #[cfg(windows)]
    if VARIANTE == "cliente" {
        use std::sync::{Mutex, Once};
        static LIGAR: Once = Once::new();
        static NOVO: Mutex<Option<serde_json::Value>> = Mutex::new(None);
        LIGAR.call_once(|| {
            std::thread::spawn(|| {
                let mut coletor = desempenho::Coletor::default();
                loop {
                    let medida = coletor.coletar();
                    *NOVO.lock().unwrap() = Some(medida);
                    std::thread::sleep(std::time::Duration::from_secs(14));
                }
            });
        });
        return NOVO.lock().unwrap().take();
    }
    None
}
