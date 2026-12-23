//! Marca e configuração fixa do MixRemote. Aqui fica a diferença de comportamento em relação ao RustDesk.
//! Chamado no começo de `load_custom_client`, antes de qualquer leitura de configuração.
use base::config::keys;
use hbb_common::{config::{
    keys::OPTION_DIRECT_SERVER, Config, APP_NAME, BUILTIN_SETTINGS, DEFAULT_DISPLAY_SETTINGS, DEFAULT_LOCAL_SETTINGS, DEFAULT_SETTINGS, HARD_SETTINGS, OVERWRITE_SETTINGS,
}, tokio};

/// `tecnico` só inicia conexões; `cliente` só recebe.
pub const VARIANTE: &str = env!("MIXREMOTE_VARIANTE", "defina MIXREMOTE_VARIANTE=tecnico ou cliente");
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
    if cliente {
        // Atendimento esquecido aberto: sem mouse nem teclado por uma hora, a conexão termina.
        iniciais.push(("allow-auto-disconnect", "Y"));
        iniciais.push(("auto-disconnect-timeout", "60"));
    } else {
        // Copiar e colar começa desligado; o técnico liga na barra da conexão quando precisar.
        let mut tela = DEFAULT_DISPLAY_SETTINGS.write().unwrap();
        tela.insert("disable_clipboard".to_owned(), "Y".to_owned());
        tela.insert(keys::OPTION_ENABLE_FILE_COPY_PASTE.to_owned(), "N".to_owned());
    }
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

/// Pedido do Técnico ao painel.
#[tokio::main(flavor = "current_thread")]
pub async fn pedir_ao_painel(pedido: &str) -> hbb_common::ResultType<String> {
    let pedido: serde_json::Value = serde_json::from_str(pedido)?;
    if pedido["acao"] == "sair" {
        crate::senhas::esquecer_todas();
    }
    Ok(pedir(&pedido).await?.to_string())
}
async fn pedir(pedido: &serde_json::Value) -> hbb_common::ResultType<serde_json::Value> {
    let base = crate::ui_interface::get_api_server();
    let chave = crate::common::get_key(false).await;
    conversar(&format!("{base}/tec/pedido"), &chave, pedido, None).await
}

/// Autorização do painel para o técnico conectar em um computador. O erro já vem pronto para a tela.
pub async fn pedir_bilhete(id: &str) -> Result<String, String> {
    // Sem servidor próprio só existe a conexão pelo IP, na mesma rede, para o primeiro teste.
    if VARIANTE != "tecnico" || !tem_servidor() {
        return Ok(String::new());
    }
    let id = id.split('@').next().unwrap_or_default();
    let pedido = serde_json::json!({ "acao": "conectar", "corpo": { "id": id }, "token": hbb_common::config::LocalConfig::get_option("mix-token") });
    let r = match hbb_common::timeout(15_000, pedir(&pedido)).await {
        Ok(Ok(r)) => r,
        x => {
            hbb_common::log::warn!("autorização: {x:?}");
            return Err("O servidor da Mix Solução não respondeu. Confira a internet e tente de novo.".to_owned());
        }
    };
    match (r["s"].as_u64(), r["v"]["bilhete"].as_str()) {
        (Some(200), Some(b)) => Ok(b.to_owned()),
        (Some(401), _) => Err("O seu acesso de hoje ainda não foi confirmado. Entre no MixRemote Técnico com o código do autenticador.".to_owned()),
        _ => Err(r["v"]["erro"].as_str().unwrap_or("O servidor recusou a conexão.").to_owned()),
    }
}

/// O Cliente com servidor só recebe conexões autorizadas pelo painel. A chave gravada na instalação mantém a
/// exigência mesmo que alguém apague o servidor nas configurações.
pub fn exige_bilhete() -> bool {
    VARIANTE == "cliente" && (tem_servidor() || !chave_da_instalacao().is_empty())
}
/// `None`: o painel respondeu que não autorizou.
pub async fn conferir_bilhete(bilhete: &str, conexao: i32) -> hbb_common::ResultType<Option<String>> {
    if bilhete.is_empty() {
        return Ok(None);
    }
    so_o_nosso_servidor().await?;
    let base = crate::common::get_api_server(Config::get_option("api-server"), Config::get_option("custom-rendezvous-server"));
    let pedido = serde_json::json!({ "acao": "autorizar", "bilhete": bilhete, "conexao": conexao });
    let r = hbb_common::timeout(15_000, falar(&format!("{base}/api/cliente"), pedido)).await??;
    match (r["nome"].as_str(), r["nao"].as_bool()) {
        (Some(nome), _) => Ok(Some(nome.to_owned())),
        (_, Some(true)) => Ok(None),
        _ => Err(hbb_common::anyhow::anyhow!("resposta desconhecida: atualize o servidor")),
    }
}

/// Gravada na instalação, em um lugar que só um administrador do Windows muda.
fn chave_da_instalacao() -> String {
    #[cfg(windows)]
    return crate::platform::windows::get_reg("ChaveServidor").trim().to_owned();
    #[cfg(not(windows))]
    String::new()
}
/// Qualquer usuário deste computador muda o servidor nas configurações. Sem conferir com a chave da instalação, ele
/// apontaria para um painel seu, que autorizaria conexões e mexeria em serviços com os poderes do Windows.
async fn so_o_nosso_servidor() -> hbb_common::ResultType<()> {
    let fixa = chave_da_instalacao();
    if !fixa.is_empty() && fixa != crate::common::get_key(true).await.trim() {
        return Err(hbb_common::anyhow::anyhow!("a chave do servidor não é a da instalação: instale o Cliente de novo"));
    }
    Ok(())
}

/// Envia um pedido cifrado e só aceita resposta de quem tem a chave privada do servidor.
/// Sem servidor próprio configurado, nada sai daqui.
async fn conversar(endereco: &str, chave: &str, conteudo: &serde_json::Value, assinar: Option<&[u8]>) -> hbb_common::ResultType<serde_json::Value> {
    use hbb_common::{anyhow::anyhow, base64::Engine as _};
    if !endereco.starts_with("http") || crate::is_public(endereco) {
        return Err(anyhow!("sem servidor configurado"));
    }
    let b64 = hbb_common::base64::engine::general_purpose::STANDARD;
    let chave = b64.decode(chave.trim())?;
    let p = crate::cofre::fechar(&chave, conteudo, assinar).ok_or_else(|| anyhow!("chave do servidor inválida"))?;
    let r = crate::post_request(endereco.to_owned(), b64.encode(&p.corpo), "").await?;
    p.abrir(&b64.decode(r.trim())?).ok_or_else(|| anyhow!("a resposta não veio do nosso servidor"))
}

/// Conversa do Cliente com o painel, cifrada e assinada com a chave deste computador, a mesma do registro no hbbs.
/// `vez` só aumenta: um pedido gravado na rede e mandado de novo é recusado.
async fn falar(endereco: &str, mut conteudo: serde_json::Value) -> hbb_common::ResultType<serde_json::Value> {
    use std::sync::atomic::{AtomicI64, Ordering};
    static VEZ: AtomicI64 = AtomicI64::new(0);
    // Um de cada vez: várias conexões chegando juntas mandariam os pedidos fora de ordem, e o painel recusaria.
    static FILA: hbb_common::tokio::sync::Mutex<()> = hbb_common::tokio::sync::Mutex::const_new(());
    let _vez = FILA.lock().await;
    let chave = crate::common::get_key(true).await;
    let (sk, pk) = Config::get_key_pair();
    conteudo["id"] = Config::get_id().into();
    conteudo["uuid"] = crate::encode64(hbb_common::get_uuid()).into();
    conteudo["pk"] = crate::encode64(pk).into();
    for _ in 0..3 {
        let agora = hbb_common::get_time();
        let anterior = VEZ.fetch_update(Ordering::SeqCst, Ordering::SeqCst, |v| Some(agora.max(v + 1))).unwrap_or(0);
        conteudo["vez"] = agora.max(anterior + 1).into();
        let mut r = conversar(endereco, &chave, &conteudo, Some(&sk)).await?;
        // O relógio daqui voltou, ou outro pedido chegou antes: o painel diz de onde continuar.
        if let Some(v) = r["v"]["vez"].as_i64() {
            VEZ.fetch_max(v, Ordering::SeqCst);
            continue;
        }
        return Ok(r["v"].take());
    }
    Err(hbb_common::anyhow::anyhow!("o painel recusou a ordem dos pedidos"))
}

/// Entra no lugar do envio aberto do RustDesk (`heartbeat`, `sysinfo` e `audit`), com o mesmo formato de resposta.
/// Sem volta para o envio sem cifra: o servidor precisa ser atualizado antes dos Clientes.
pub async fn avisar(url: &str, corpo: &str) -> hbb_common::ResultType<String> {
    let Some((base, rota)) = url.split_once("/api/") else { return Ok(String::new()) };
    let acao = match rota {
        "heartbeat" => "sinal",
        "sysinfo" => "dados",
        "audit/conn" => "conexao",
        // Nomes de arquivos e alarmes: o nosso painel não usa, então não saem do computador.
        _ => return Ok(String::new()),
    };
    let mut conteudo: serde_json::Value = serde_json::from_str(corpo)?;
    conteudo["acao"] = acao.into();
    let r = falar(&format!("{base}/api/cliente"), conteudo).await?;
    Ok(r.as_str().map(str::to_owned).unwrap_or_else(|| r.to_string()))
}

/// O painel avisou que há um pedido de serviço, que é buscado em outra conversa.
pub fn atender_painel(sinal: &str) {
    #[cfg(windows)]
    if VARIANTE == "cliente" {
        use std::sync::atomic::{AtomicBool, Ordering};
        static ATENDENDO: AtomicBool = AtomicBool::new(false);
        if ATENDENDO.swap(true, Ordering::SeqCst) {
            return;
        }
        let endereco = sinal.replace("/api/heartbeat", "/api/cliente");
        std::thread::spawn(move || {
            if let Err(e) = atender(&endereco) {
                hbb_common::throttled_log!(crate::common::API_LOG_INTERVAL, warn, "serviços: {e}");
            }
            ATENDENDO.store(false, Ordering::SeqCst);
        });
    }
    #[cfg(not(windows))]
    let _ = sinal;
}

/// O servidor de IDs é quem aceita ou recusa o número. Recusado ou sem resposta, o ID anterior volta.
#[cfg(windows)]
async fn trocar_id(de: &str, novo: &str) -> Result<(), String> {
    if !(6..=10).contains(&novo.len()) || novo.starts_with('0') || !novo.bytes().all(|c| c.is_ascii_digit()) {
        return Err("Número inválido.".to_owned());
    }
    let por = |id: &str| {
        Config::set_key_confirmed(false);
        Config::set_id(id);
    };
    por(novo);
    let mut erro = "O servidor de IDs não respondeu a tempo. O computador continua com o ID anterior.";
    for _ in 0..90 {
        hbb_common::sleep(0.5).await;
        // Número de outro computador: o programa recebe a recusa e sorteia um ID (`Config::update_id`).
        if Config::get_id() != novo {
            erro = "Esse ID já pertence a outro computador no servidor. Escolha outro número.";
            break;
        }
        if Config::get_key_confirmed() {
            hbb_common::log::info!("ID trocado pelo painel: {de} para {novo}");
            return Ok(());
        }
    }
    hbb_common::log::warn!("troca do ID {de} para {novo}: {erro}");
    por(de);
    Err(erro.to_owned())
}

/// Enquanto alguém olha a lista, busca a cada 2 segundos, para o pedido não esperar o próximo aviso.
#[cfg(windows)]
#[tokio::main(flavor = "current_thread")]
async fn atender(endereco: &str) -> hbb_common::ResultType<()> {
    use desempenho::servicos::{listar, mudar, Acao};
    use serde_json::json;
    use std::time::{Duration, Instant};
    so_o_nosso_servidor().await?;
    let mut fim = Instant::now() + Duration::from_secs(60);
    while Instant::now() < fim {
        let pedido = falar(endereco, json!({ "acao": "buscar" })).await?;
        if let Some(novo) = pedido["trocar"].as_str() {
            let de = Config::get_id();
            let resposta = match trocar_id(&de, novo).await {
                Ok(()) => json!({ "acao": "trocado", "de": de }),
                Err(e) => json!({ "acao": "troca-falhou", "erro": e }),
            };
            falar(endereco, resposta).await?;
            continue;
        }
        let mut resposta = json!({ "acao": "resultado" });
        if let (Some(n), Some(servico)) = (pedido["acao"].as_i64(), pedido["servico"].as_str()) {
            let acao = match pedido["fazer"].as_str() {
                Some("iniciar") => Some(Acao::Iniciar),
                Some("parar") => Some(Acao::Parar),
                Some("reiniciar") => Some(Acao::Reiniciar),
                _ => None,
            };
            resposta["n"] = json!(n);
            match acao.ok_or_else(|| "Pedido desconhecido. Atualize o MixRemote Cliente.".to_owned()).and_then(|a| mudar(servico, a)) {
                Ok(outros) => resposta["outros"] = json!(outros.join(", ")),
                Err(e) => resposta["erro"] = json!(e),
            }
            hbb_common::log::info!("serviço {servico}: {}", pedido["fazer"]);
        } else if pedido["listar"] != true {
            hbb_common::sleep(2.).await;
            continue;
        }
        match listar() {
            Ok(l) => resposta["lista"] = json!(l),
            Err(e) if resposta["n"].is_null() => resposta["erro"] = json!(e),
            Err(_) => {}
        }
        falar(endereco, resposta).await?;
        fim = Instant::now() + Duration::from_secs(60);
    }
    Ok(())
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
