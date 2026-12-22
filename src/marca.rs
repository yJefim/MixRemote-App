//! Marca e configuração fixa do MixRemote. É a única diferença de comportamento em relação ao RustDesk.
//! Chamado no começo de `load_custom_client`, antes de qualquer leitura de configuração.
use base::config::keys;
use hbb_common::config::{keys::OPTION_DIRECT_SERVER, APP_NAME, DEFAULT_LOCAL_SETTINGS, DEFAULT_SETTINGS, HARD_SETTINGS, OVERWRITE_SETTINGS};

/// `tecnico` só inicia conexões; `cliente` só recebe.
const VARIANTE: &str = env!("MIXREMOTE_VARIANTE", "defina MIXREMOTE_VARIANTE=tecnico ou cliente");
/// Servidor próprio. Sem ele, vale o que estiver em Configurações > Rede.
const HBBS: Option<&str> = option_env!("MIXREMOTE_HBBS");
const CHAVE_HBBS: Option<&str> = option_env!("MIXREMOTE_CHAVE_HBBS");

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

    // Decisão da empresa: a tela do cliente não é gravada e o aviso de conexão não se esconde.
    let mut fixos = OVERWRITE_SETTINGS.write().unwrap();
    for k in [keys::OPTION_ENABLE_RECORD_SESSION, keys::OPTION_ALLOW_AUTO_RECORD_INCOMING, "allow-hide-cm"] {
        fixos.insert(k.to_owned(), "N".to_owned());
    }
}
