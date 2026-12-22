//! Conversa completa com um portal de mentira, em localhost.
use futures_util::{SinkExt, StreamExt};
use mixremote::{agente::*, bilhete, endereco::Portal, identidade::Identidade, senha::Senha};
use serde_json::{json, Value};
use std::{path::PathBuf, sync::{Arc, Mutex}, time::Duration};
use tokio::{io::{AsyncReadExt, AsyncWriteExt}, net::{TcpListener, TcpStream}, time::timeout};
use tokio_tungstenite::{accept_async, tungstenite::Message, WebSocketStream};

#[derive(Clone, Default)]
struct Falso(Arc<Mutex<(Option<String>, Vec<i32>)>>);

impl Rustdesk for Falso {
    fn id(&self) -> String { "123456789".into() }
    fn definir_senha(&self, s: Option<&Senha>) { self.0.lock().unwrap().0 = s.map(|s| s.expor().to_owned()); }
    fn derrubar(&self, c: Vec<i32>) { self.0.lock().unwrap().1.extend(c); }
}

type Ws = WebSocketStream<TcpStream>;

async fn receber(ws: &mut Ws) -> Value {
    loop {
        match timeout(Duration::from_secs(10), ws.next()).await.expect("sem mensagem").unwrap().unwrap() {
            Message::Text(t) => return serde_json::from_str(&t).unwrap(),
            _ => continue,
        }
    }
}
async fn enviar(ws: &mut Ws, v: Value) { ws.send(Message::text(v.to_string())).await.unwrap(); }

async fn aceitar(l: &TcpListener) -> (Ws, Value) {
    let (s, _) = timeout(Duration::from_secs(10), l.accept()).await.expect("não ligou").unwrap();
    let mut ws = accept_async(s).await.unwrap();
    enviar(&mut ws, json!({ "tipo": "desafio", "nonce": "abc" })).await;
    let id = receber(&mut ws).await;
    (ws, id)
}

async fn ate(f: impl Fn() -> bool) {
    timeout(Duration::from_secs(5), async { while !f() { tokio::time::sleep(Duration::from_millis(20)).await } }).await.expect("não aconteceu");
}

fn pasta(nome: &str) -> PathBuf {
    std::env::temp_dir().join(format!("mix-{nome}-{}", std::process::id())).join("mixremote.json")
}

async fn preparar(nome: &str) -> (TcpListener, Agente<Falso>, Falso, PathBuf) {
    let l = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let portal = Portal::novo(&format!("http://127.0.0.1:{}", l.local_addr().unwrap().port())).unwrap();
    let (falso, caminho) = (Falso::default(), pasta(nome));
    let a = Agente::iniciar(portal, caminho.clone(), falso.clone());
    (l, a, falso, caminho)
}

#[tokio::test]
async fn cadastro_acesso_queda_e_revogacao() {
    let (l, a, falso, caminho) = preparar("completo").await;
    a.cadastrar("COD-1".into(), "pessoa".into());
    let (mut ws, id) = aceitar(&l).await;
    assert_eq!((id["tipo"].as_str(), id["codigo"].as_str(), id["rustdeskId"].as_str()), (Some("registrar"), Some("COD-1"), Some("123456789")));
    assert_eq!(id["usuario"], "pessoa");
    enviar(&mut ws, json!({ "tipo": "pronto", "id": "x", "empresa": "Empresa Exemplo" })).await;
    ate(|| a.estado().online).await;
    assert_eq!(a.estado().empresa, "Empresa Exemplo");
    assert!(Identidade::ler(&caminho).unwrap().unwrap().confirmada);

    // Sem pedido, ninguém entra.
    assert!(!a.aceita_conexao());
    assert_eq!(a.autorizar("s", 1), None);

    enviar(&mut ws, json!({ "tipo": "liberar", "pedido": "p1", "tecnico": "Técnico Um" })).await;
    let r = receber(&mut ws).await;
    assert_eq!((r["tipo"].as_str(), r["pedido"].as_str(), r["validade"].as_u64()), (Some("liberado"), Some("p1"), Some(60)));
    assert_eq!(falso.0.lock().unwrap().0.as_deref(), r["senha"].as_str());

    enviar(&mut ws, json!({ "tipo": "liberar", "pedido": "p2", "tecnico": "Técnico Dois" })).await;
    assert_eq!(receber(&mut ws).await["tipo"], "negado");

    // Iniciada a conexão, a senha deixa de valer.
    assert_eq!(a.autorizar("s", 1).as_deref(), Some("Técnico Um"));
    assert_eq!(falso.0.lock().unwrap().0, None);
    assert_eq!(a.tecnicos(), ["Técnico Um"]);
    assert_eq!(receber(&mut ws).await, json!({ "tipo": "sessao", "pedido": "p1", "estado": "inicio" }));

    // A ligação cai: a sessão continua, e o programa volta com `entrar` e a mesma chave.
    drop(ws);
    let (mut ws, id2) = aceitar(&l).await;
    assert_eq!((id2["tipo"].as_str(), &id2["chave"]), (Some("entrar"), &id["chave"]));
    assert!(id2.get("codigo").is_none());
    enviar(&mut ws, json!({ "tipo": "pronto", "id": "x", "empresa": "Empresa Exemplo" })).await;
    assert_eq!(receber(&mut ws).await["estado"], "inicio");

    enviar(&mut ws, json!({ "tipo": "encerrar", "pedido": "p1" })).await;
    ate(|| falso.0.lock().unwrap().1 == [1]).await;
    a.conexao_fechada(1);
    assert_eq!(receber(&mut ws).await, json!({ "tipo": "sessao", "pedido": "p1", "estado": "fim" }));

    enviar(&mut ws, json!({ "tipo": "revogado" })).await;
    ate(|| !a.estado().autorizado).await;
    assert!(!caminho.exists());
    std::fs::remove_dir_all(caminho.parent().unwrap()).unwrap();
}

#[tokio::test]
async fn codigo_recusado_nao_deixa_rastro_e_revogar_corta_na_hora() {
    let (l, a, falso, caminho) = preparar("recusa").await;
    a.cadastrar("RUIM".into(), "pessoa".into());
    let (mut ws, _) = aceitar(&l).await;
    enviar(&mut ws, json!({ "tipo": "erro", "codigo": "codigo", "erro": "Código vencido" })).await;
    ate(|| a.estado().erro == "Código vencido").await;
    assert!(!caminho.exists() && !a.estado().autorizado);

    a.cadastrar("BOM".into(), "pessoa".into());
    let (mut ws, _) = aceitar(&l).await;
    enviar(&mut ws, json!({ "tipo": "pronto", "id": "x", "empresa": "E" })).await;
    ate(|| a.estado().online).await;
    enviar(&mut ws, json!({ "tipo": "liberar", "pedido": "p", "tecnico": "T" })).await;
    receber(&mut ws).await;
    a.autorizar("s", 7).unwrap();
    enviar(&mut ws, json!({ "tipo": "liberar", "pedido": "q", "tecnico": "T" })).await;
    ate(|| falso.0.lock().unwrap().0.is_some()).await;
    a.revogar();
    // Antes de qualquer ida à rede: senha sem valor e conexão derrubada.
    assert_eq!(*falso.0.lock().unwrap(), (None, vec![7]));
    assert!(!a.aceita_conexao());
    ate(|| !caminho.exists()).await;
    std::fs::remove_dir_all(caminho.parent().unwrap()).unwrap();
}

#[tokio::test]
async fn cadastro_com_resposta_perdida_volta_com_entrar() {
    let (l, a, _, caminho) = preparar("perdida").await;
    a.cadastrar("COD".into(), "pessoa".into());
    let (ws, id) = aceitar(&l).await;
    drop(ws);
    let (mut ws, id2) = aceitar(&l).await;
    assert_eq!((id2["tipo"].as_str(), &id2["chave"]), (Some("entrar"), &id["chave"]));
    enviar(&mut ws, json!({ "tipo": "pronto", "id": "x", "empresa": "E" })).await;
    ate(|| a.estado().online).await;
    std::fs::remove_dir_all(caminho.parent().unwrap()).unwrap();
}

async fn responder(l: TcpListener, status: &'static str, corpo: String) -> String {
    let (mut s, _) = l.accept().await.unwrap();
    let mut pedido = String::new();
    let mut b = [0u8; 2048];
    while !pedido.contains("\"}") {
        let n = s.read(&mut b).await.unwrap();
        pedido.push_str(std::str::from_utf8(&b[..n]).unwrap());
    }
    let r = format!("HTTP/1.1 {status}\r\ncontent-type: application/json\r\ncontent-length: {}\r\nlocation: http://127.0.0.1:1/\r\n\r\n{corpo}", corpo.len());
    s.write_all(r.as_bytes()).await.unwrap();
    pedido.to_lowercase()
}

async fn trocar(status: &'static str, corpo: Value) -> (anyhow::Result<bilhete::Acesso>, String) {
    let l = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let origem = format!("http://127.0.0.1:{}", l.local_addr().unwrap().port());
    let portal = Portal::novo(&origem).unwrap();
    let t = tokio::spawn(responder(l, status, corpo.to_string()));
    let r = bilhete::trocar(&portal, "bilhete-de-teste-0001").await;
    let pedido = t.await.unwrap();
    assert!(pedido.contains(&format!("origin: {origem}")) && pedido.starts_with("post /api/app/bilhete "));
    (r, pedido)
}

#[tokio::test]
async fn troca_do_bilhete() {
    let bom = json!({ "rustdeskId": "123456789", "senha": "uso-1", "computador": "PC Exemplo", "empresa": "Empresa Exemplo" });
    let (r, pedido) = trocar("200 OK", bom.clone()).await;
    let r = r.unwrap();
    assert_eq!((r.rustdesk_id.as_str(), r.senha.expor(), r.computador.as_str()), ("123456789", "uso-1", "PC Exemplo"));
    // O bilhete vai no corpo, nunca no endereço.
    assert!(!pedido.lines().next().unwrap().contains("bilhete-de-teste"));

    let e = trocar("410 Gone", json!({ "erro": "Bilhete vencido" })).await.0.unwrap_err();
    assert_eq!(e.to_string(), "Bilhete vencido");

    let mut desvio = bom.clone();
    desvio["rustdeskId"] = json!("123456789@outro.exemplo.invalid");
    assert!(trocar("200 OK", desvio).await.0.is_err());
    assert!(trocar("302 Found", bom).await.0.is_err(), "não segue redirecionamento");
}
