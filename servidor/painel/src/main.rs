//! Painel administrativo do MixRemote. Atende na porta 21114, onde os programas já procuram por ele:
//! `/api/*`  avisos que o MixRemote Cliente envia sozinho (está ligado, dados do computador, conexões);
//! `/tec/pedido`  pedidos cifrados do MixRemote Técnico;
//! `/adm/*`  cadastro, só pelo navegador do próprio computador do servidor.
mod autorizacao;
mod banco;
mod codigo;
mod cofre;
mod porta;
mod seguranca;
mod servicos;
mod trocas;

use axum::{
    body::Bytes,
    extract::{ConnectInfo, DefaultBodyLimit, Path, State},
    http::{header, HeaderMap, HeaderValue, StatusCode},
    response::{Html, IntoResponse, Response},
    routing::{get, post},
    serve::ListenerExt,
    Router,
};
use rusqlite::{params, Connection, OptionalExtension};
use serde_json::{json, Value};
use std::{net::{IpAddr, SocketAddr}, sync::{Arc, Mutex}, time::{SystemTime, UNIX_EPOCH}};
use tokio::sync::{Semaphore, SemaphorePermit};

/// O Cliente avisa a cada 15 segundos. Três avisos perdidos: desligado.
const LIGADO: i64 = 50;
/// O código do autenticador vale até a madrugada seguinte, em cada computador: 4 horas da manhã, no horário de Brasília.
const VIRADA: i64 = 7 * 3600;
const HORAS_ADM: i64 = 8;
/// Computadores que ainda não têm empresa. O limite impede que alguém na rede encha o cadastro.
const MAX_NOVOS: i64 = 200;
/// Conexões registradas por computador: abertas ao mesmo tempo e em 24 horas. Os avisos chegam sem senha.
const MAX_ABERTAS: i64 = 20;
const MAX_POR_DIA: i64 = 500;
const MAX_POR_DIA_SEM_EMPRESA: i64 = 50;
/// Cada conferência de senha usa 19 MB de memória.
const MAX_CONFERENCIAS: usize = 2;

struct Painel { banco: Mutex<Connection>, tentativas: seguranca::Tentativas, vagas: Semaphore, cofre: cofre::Cofre, servicos: servicos::Servicos, bilhetes: autorizacao::Bilhetes, trocas: trocas::Trocas }
type E = State<Arc<Painel>>;

struct Erro(StatusCode, String);
type R = Result<Response, Erro>;
impl From<rusqlite::Error> for Erro {
    fn from(e: rusqlite::Error) -> Self {
        eprintln!("banco: {e}");
        Erro(StatusCode::INTERNAL_SERVER_ERROR, "O painel não conseguiu gravar. Tente de novo.".into())
    }
}
impl IntoResponse for Erro {
    fn into_response(self) -> Response { (self.0, axum::Json(json!({ "erro": self.1 }))).into_response() }
}
fn erro<T>(texto: &str) -> Result<T, Erro> { Err(Erro(StatusCode::BAD_REQUEST, texto.into())) }
fn ok(v: Value) -> R { Ok(axum::Json(v).into_response()) }

fn agora() -> i64 { SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64) }
/// Quando o código do autenticador digitado agora deixa de valer. Quem entra perto da virada fica até a do dia seguinte.
fn fim_do_dia(t: i64) -> i64 {
    let fim = ((t - VIRADA).div_euclid(86400) + 1) * 86400 + VIRADA;
    if fim - t < 3 * 3600 { fim + 86400 } else { fim }
}
fn corpo(b: &Bytes) -> Result<Value, Erro> {
    serde_json::from_slice(b).map_err(|_| Erro(StatusCode::BAD_REQUEST, "Pedido inválido.".into()))
}
/// Texto do pedido, sem caracteres de controle e no tamanho máximo.
fn texto(v: &Value, campo: &str, max: usize) -> String {
    v[campo].as_str().unwrap_or("").chars().filter(|c| !c.is_control()).take(max).collect::<String>().trim().to_owned()
}
fn ip(a: SocketAddr) -> IpAddr { a.ip().to_canonical() }
fn id_valido(id: &str) -> bool { (6..=24).contains(&id.len()) && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_') }

// ---------------------------------------------------------------- avisos do Cliente

/// Computador conhecido e com o mesmo identificador da primeira vez. Outro programa não assume o lugar dele.
/// `assinante`: chave de quem assinou o pedido. Depois da primeira assinatura, só ela vale, e nada aberto é aceito.
fn conhecido(c: &Connection, v: &Value, assinante: Option<&str>) -> Result<Option<String>, Erro> {
    let (id, uuid) = (texto(v, "id", 24), texto(v, "uuid", 200));
    if !id_valido(&id) || uuid.is_empty() { return Ok(None); }
    let guardado: Option<(String, Option<String>)> = c.query_row("SELECT uuid, chave FROM computadores WHERE id=?1", [&id], |l| Ok((l.get(0)?, l.get(1)?))).optional()?;
    // Uuid vazio: cadastrado à mão no painel. O primeiro aviso completa o cadastro.
    let Some((_, chave)) = guardado.filter(|(g, _)| *g == uuid || g.is_empty()) else { return Ok(None) };
    if chave.is_some() && chave.as_deref() != assinante { return Ok(None); }
    c.execute("UPDATE computadores SET uuid=?1, chave=coalesce(chave, ?2) WHERE id=?3 AND (uuid='' OR chave IS NULL)", params![uuid, assinante, id])?;
    Ok(Some(id))
}

enum Outro { Conhecido(String), Esperar, Nao }
/// Um computador já cadastrado que aparece com outro ID continua sendo o mesmo: a chave e o identificador dele provam.
/// O nome, a empresa e o histórico passam para o ID novo.
fn com_outro_id(c: &Connection, trocas: &trocas::Trocas, v: &Value, assinante: &str, t: i64) -> Result<Outro, Erro> {
    let (id, uuid) = (texto(v, "id", 24), texto(v, "uuid", 200));
    if !id_valido(&id) || uuid.is_empty() || c.query_row("SELECT 1 FROM computadores WHERE id=?1", [&id], |_| Ok(())).optional()?.is_some() { return Ok(Outro::Nao); }
    let mesmos: Vec<(String, i64, i64)> = c.prepare_cached("SELECT id, coalesce(visto,0), vez FROM computadores WHERE chave=?1 AND uuid=?2 LIMIT 2")?
        .query_map(params![assinante, uuid], |l| Ok((l.get(0)?, l.get(1)?, l.get(2)?)))?.collect::<Result<_, _>>()?;
    let [(de, visto, vez)] = &mesmos[..] else { return Ok(Outro::Nao) };
    // Um aviso gravado na rede antes da troca não pode desfazer nada.
    if v["vez"].as_i64().unwrap_or(0) <= *vez { return Ok(Outro::Esperar); }
    let pedida = v["acao"] == "trocado" && v["de"] == de.as_str() && trocas.confirmar(de, &id);
    if !pedida && *visto >= t - LIGADO {
        return Ok(if trocas.esperar(&id, t) { Outro::Esperar } else { Outro::Nao });
    }
    banco::trocar_id(c, de, &id)?;
    trocas.esquecer(de);
    trocas.reconhecido(&id);
    Ok(Outro::Conhecido(id))
}
/// O administrador excluiu este computador e pediu para ele não voltar sozinho.
fn excluido(c: &Connection, v: &Value) -> Result<bool, Erro> {
    Ok(c.query_row("SELECT 1 FROM excluidos WHERE uuid=?1 OR (uuid='' AND id=?2)", params![texto(v, "uuid", 200), texto(v, "id", 24)], |_| Ok(())).optional()?.is_some())
}

/// Refaz o que o Cliente informou, só com os campos conhecidos e em quantidade limitada.
fn desempenho(v: &Value, t: i64) -> Option<Value> {
    if !v.is_object() { return None; }
    let n = |v: &Value, campo: &str| v[campo].as_u64().filter(|x| *x < 1 << 53);
    let lista = |v: &Value, max: usize, f: &dyn Fn(&Value) -> Value| -> Vec<Value> {
        v.as_array().map(|l| l.iter().take(max).map(f).collect()).unwrap_or_default()
    };
    let (cpu, mem) = (&v["cpu"], &v["memoria"]);
    Some(json!({
        "em": t,
        "cpu": { "modelo": texto(cpu, "modelo", 80), "nucleos": n(cpu, "nucleos"), "logicos": n(cpu, "logicos"), "uso": n(cpu, "uso").map(|x| x.min(100)) },
        "memoria": { "total": n(mem, "total"), "usada": n(mem, "usada"), "pentes": lista(&mem["pentes"], 16, &|p| json!({
            "modelo": texto(p, "modelo", 80), "tipo": texto(p, "tipo", 10), "tamanho": n(p, "tamanho"), "mhz": n(p, "mhz") })) },
        "discos": lista(&v["discos"], 32, &|d| json!({
            "modelo": texto(d, "modelo", 80), "tipo": texto(d, "tipo", 10), "tamanho": n(d, "tamanho"),
            "volumes": lista(&d["volumes"], 26, &|x| json!({ "letra": texto(x, "letra", 1), "total": n(x, "total"), "livre": n(x, "livre") })) })),
    }))
}

/// "Estou ligado". A resposta pode pedir os dados do computador, encerrar conexões ou avisar que há um serviço a mudar.
fn sinal(p: &Painel, c: &Connection, v: &Value, de: IpAddr, assinante: Option<&str>) -> Result<Value, Erro> {
    let Some(id) = conhecido(c, v, assinante)? else {
        let existe = c.query_row("SELECT 1 FROM computadores WHERE id=?1", [texto(v, "id", 24)], |_| Ok(())).optional()?.is_some();
        // Desconhecido: pede os dados do computador para cadastrar.
        return Ok(if existe || excluido(c, v)? { json!({}) } else { json!({ "sysinfo": true }) });
    };
    let t = agora();
    c.execute("UPDATE computadores SET visto=?1, ip=?2, desempenho=coalesce(?4, desempenho) WHERE id=?3",
        params![t, de.to_string(), id, desempenho(&v["desempenho"], t).map(|x| x.to_string())])?;
    let abertas: Vec<i64> = v["conns"].as_array().map(|l| l.iter().filter_map(Value::as_i64).collect()).unwrap_or_default();
    banco::conferir_conexoes(c, &id, &abertas, t)?;
    c.execute("DELETE FROM liberadas WHERE computador=?1 AND em<?2 AND conexao NOT IN (SELECT value FROM json_each(?3))", params![id, t - 60, json!(abertas).to_string()])?;
    let encerrar: bool = c.query_row("SELECT encerrar FROM computadores WHERE id=?1", [&id], |l| l.get(0))?;
    if encerrar {
        c.execute("UPDATE computadores SET encerrar=0 WHERE id=?1", [&id])?;
        return Ok(json!({ "disconnect": abertas }));
    }
    // Quem perdeu o acesso, ou o perfil, sai também das conexões já abertas.
    let mut b = c.prepare_cached("SELECT conexao, usuario FROM liberadas WHERE computador=?1")?;
    let donos: Vec<(i64, i64)> = b.query_map([&id], |l| Ok((l.get(0)?, l.get(1)?)))?.collect::<Result<_, _>>()?;
    let mut cortar = Vec::new();
    for (n, dono) in donos {
        if abertas.contains(&n) && !pode_conectar(c, dono, &id)? { cortar.push(n); }
    }
    if !cortar.is_empty() { return Ok(json!({ "disconnect": cortar })); }
    Ok(if p.servicos.chama(&id) || p.trocas.chama(&id, t) { json!({ "mix": true }) } else { json!({}) })
}

// Clientes até a beta 0.8.0 avisam sem cifra. Valem só para o computador que ainda não assinou nenhum aviso.
async fn sinal_aberto(State(p): E, ConnectInfo(a): ConnectInfo<SocketAddr>, b: Bytes) -> R {
    ok(sinal(&p, &p.banco.lock().unwrap(), &corpo(&b)?, ip(a), None)?)
}
async fn dados_abertos(State(p): E, ConnectInfo(a): ConnectInfo<SocketAddr>, b: Bytes) -> R {
    dados(&p.banco.lock().unwrap(), &corpo(&b)?, ip(a), None)?;
    Ok("SYSINFO_UPDATED".into_response())
}
async fn conexao_aberta(State(p): E, Path(tipo): Path<String>, b: Bytes) -> R {
    if tipo == "conn" { conexao(&p.banco.lock().unwrap(), &corpo(&b)?, None)?; }
    // O Cliente repete o aviso até receber uma resposta vazia.
    Ok("".into_response())
}

/// Conversa cifrada e assinada do Cliente: avisos, busca de um pedido de serviço e o resultado dele.
async fn cliente(State(p): E, ConnectInfo(a): ConnectInfo<SocketAddr>, b: Bytes) -> R {
    let Some(x) = p.cofre.abrir(&b) else { return erro("Pedido inválido.") };
    let (v, assinante) = (&x.pedido, x.assinante());
    let r = cliente_acao(&p, v, assinante.as_deref(), ip(a))?;
    x.responder(200, &r).map(IntoResponse::into_response).ok_or(Erro(StatusCode::INTERNAL_SERVER_ERROR, "Tente de novo.".into()))
}
fn cliente_acao(p: &Painel, v: &Value, assinante: Option<&str>, de: IpAddr) -> Result<Value, Erro> {
    let t = agora();
    let c = p.banco.lock().unwrap();
    // Os Clientes até a beta 0.8.0 não assinam: avisam pelo caminho antigo e ficam sem a aba Serviços.
    let Some(assinante) = assinante else { return erro("Assinatura inválida.") };
    let mut id = conhecido(&c, v, Some(assinante))?;
    if id.is_none() {
        match com_outro_id(&c, &p.trocas, v, assinante, t)? {
            Outro::Conhecido(novo) => id = Some(novo),
            Outro::Esperar => return Ok(json!({})),
            Outro::Nao => {}
        }
    }
    let assinante = Some(assinante);
    if let Some(id) = &id {
        let ultima: i64 = c.query_row("SELECT vez FROM computadores WHERE id=?1", [id], |l| l.get(0))?;
        let vez = v["vez"].as_i64().unwrap_or(0);
        if vez <= ultima { return Ok(json!({ "vez": ultima })); }
        c.execute("UPDATE computadores SET vez=?1 WHERE id=?2", params![vez, id])?;
    }
    match v["acao"].as_str() {
        Some("sinal") => return sinal(p, &c, v, de, assinante),
        Some("dados") => { dados(&c, v, de, assinante)?; return Ok(json!("SYSINFO_UPDATED")); }
        Some("conexao") => { conexao(&c, v, assinante)?; return Ok(json!("")); }
        _ => {}
    }
    let Some(id) = id else { return erro("Computador desconhecido.") };
    vencer(p, &c, t)?;
    match v["acao"].as_str() {
        // Alguém quer entrar neste computador. Sem um bilhete daqui, o Cliente recusa antes de olhar a senha.
        Some("autorizar") => {
            let dono = p.bilhetes.usar(&texto(v, "bilhete", 100), &id, t);
            let (Some(dono), Some(n)) = (dono, v["conexao"].as_i64()) else { return Ok(json!({ "nao": true })) };
            if !pode_conectar(&c, dono, &id)? { return Ok(json!({ "nao": true })); }
            c.execute("INSERT OR REPLACE INTO liberadas (computador, conexao, usuario, em) VALUES (?1,?2,?3,?4)", params![id, n, dono, t])?;
            Ok(json!({ "nome": c.query_row("SELECT nome FROM usuarios WHERE id=?1", [dono], |l| l.get::<_, String>(0))? }))
        }
        Some("buscar") => Ok(match p.trocas.buscar(&id, t) { Some(novo) => json!({ "trocar": novo }), None => p.servicos.buscar(&id, t) }),
        Some("trocado") => Ok(json!({})),
        Some("troca-falhou") => { p.trocas.falhou(&id, &texto(v, "erro", 300), t); Ok(json!({})) }
        Some("resultado") => {
            let texto_erro = texto(v, "erro", 600);
            let lista = v["lista"].as_array().map(|l| l.iter().take(1000).map(|s| json!({
                "nome": texto(s, "nome", 256), "titulo": texto(s, "titulo", 256), "estado": texto(s, "estado", 10),
                "inicio": texto(s, "inicio", 12), "essencial": s["essencial"] != false })).collect::<Vec<_>>());
            let n = v["n"].as_i64();
            if p.servicos.resultado(&id, n, lista.map(Value::from), texto_erro.clone(), t) {
                let outros = texto(v, "outros", 300);
                let resultado = if !texto_erro.is_empty() { texto_erro.clone() } else if outros.is_empty() { "Feito.".into() } else { format!("Feito. Também: {outros}.") };
                c.execute("UPDATE acoes SET fim=?1, certo=?2, resultado=?3 WHERE id=?4 AND computador=?5", params![t, texto_erro.is_empty(), resultado, n, id])?;
            }
            Ok(json!({}))
        }
        _ => erro("Pedido inválido."),
    }
}
fn vencer(p: &Painel, c: &Connection, t: i64) -> Result<(), Erro> {
    for (acao, motivo) in p.servicos.vencidos(t) {
        c.execute("UPDATE acoes SET fim=?1, resultado=?2 WHERE id=?3", params![t, motivo, acao])?;
    }
    Ok(())
}

/// O que a aba Serviços mostra, para o técnico e para o painel. Quem chama já conferiu se a pessoa vê o computador.
fn ver_servicos(p: &Painel, c: &Connection, id: &str) -> Result<Value, Erro> {
    let t = agora();
    vencer(p, c, t)?;
    let ligado: bool = c.query_row("SELECT coalesce(visto,0)>=?2 FROM computadores WHERE id=?1", params![id, t - LIGADO], |l| l.get(0))?;
    let mut v = if ligado { p.servicos.ver(id, t) } else { json!({ "desligado": true }) };
    let ultima = c.query_row("SELECT id, servico, fazer, certo, resultado, quem, inicio FROM acoes WHERE computador=?1 AND fim IS NOT NULL ORDER BY id DESC LIMIT 1", [id], |l|
        Ok(json!({ "id": l.get::<_, i64>(0)?, "servico": l.get::<_, String>(1)?, "fazer": l.get::<_, String>(2)?, "certo": l.get::<_, bool>(3)?,
            "resultado": l.get::<_, String>(4)?, "quem": l.get::<_, String>(5)?, "inicio": l.get::<_, i64>(6)? }))).optional()?;
    v["ultima"] = json!(ultima.map(|mut u: Value| {
        // Ao reiniciar, os dependentes já voltaram a ligar: citá-los só confunde. Eles ficam no histórico.
        if u["certo"] == true && u["fazer"] == "reiniciar" { u["resultado"] = json!("Feito."); }
        u
    }));
    v["agora"] = json!(t);
    Ok(v)
}
fn pedir_servico(p: &Painel, c: &Connection, v: &Value, quem: &str) -> Result<Value, Erro> {
    let (id, servico, fazer, t) = (texto(v, "id", 24), texto(v, "servico", 256), texto(v, "fazer", 10), agora());
    if servico.is_empty() || !servicos::fazer_valido(&fazer) { return erro("Pedido inválido."); }
    vencer(p, c, t)?;
    let ligado = c.query_row("SELECT 1 FROM computadores WHERE id=?1 AND visto>=?2", params![id, t - LIGADO], |_| Ok(())).optional()?;
    if ligado.is_none() { return erro("O computador está desligado."); }
    // O Cliente confere de novo: aqui é só para avisar antes.
    match p.servicos.essencial(&id, &servico) {
        None => return erro("Esse serviço não está na lista do computador. Espere a lista carregar."),
        Some(true) if fazer != "iniciar" => return erro("Esse serviço é essencial e não pode ser parado."),
        _ => {}
    }
    if p.servicos.ocupado(&id) { return erro("Já há um pedido em andamento neste computador."); }
    c.execute("INSERT INTO acoes (computador, quem, servico, fazer, inicio) VALUES (?1,?2,?3,?4,?5)", params![id, quem, servico, fazer, t])?;
    p.servicos.pedir(&id, c.last_insert_rowid(), &servico, &fazer, t);
    c.execute("DELETE FROM acoes WHERE fim<?1", [t - 365 * 86400])?;
    Ok(json!({}))
}

fn dados(c: &Connection, v: &Value, de: IpAddr, assinante: Option<&str>) -> Result<(), Erro> {
    let (id, uuid) = (texto(v, "id", 24), texto(v, "uuid", 200));
    if !id_valido(&id) || uuid.is_empty() { return erro("Computador inválido."); }
    if conhecido(c, v, assinante)?.is_none() {
        let existe = c.query_row("SELECT 1 FROM computadores WHERE id=?1", [&id], |_| Ok(())).optional()?.is_some();
        let novos: i64 = c.query_row("SELECT count(*) FROM computadores WHERE empresa IS NULL", [], |l| l.get(0))?;
        if existe || novos >= MAX_NOVOS || excluido(c, v)? { return Ok(()); }
        c.execute("INSERT INTO computadores (id, uuid, criado, chave, vez) VALUES (?1, ?2, ?3, ?4, ?5)", params![id, uuid, agora(), assinante, v["vez"].as_i64().unwrap_or(0)])?;
    }
    c.execute(
        "UPDATE computadores SET nome=?1, usuario=?2, sistema=?3, processador=?4, memoria=?5, versao=?6, visto=?7, ip=?8 WHERE id=?9",
        params![texto(v, "hostname", 80), texto(v, "username", 80), texto(v, "os", 120), texto(v, "cpu", 160),
            texto(v, "memory", 20), texto(v, "version", 20), agora(), de.to_string(), id],
    )?;
    Ok(())
}

/// Início ou fim de uma conexão.
fn conexao(c: &Connection, v: &Value, assinante: Option<&str>) -> Result<(), Erro> {
    let (Some(id), Some(n)) = (conhecido(c, v, assinante)?, v["conn_id"].as_i64()) else { return Ok(()) };
    let t = agora();
    if v["action"] == "close" {
        c.execute("UPDATE conexoes SET fim=?1 WHERE computador=?2 AND conexao=?3 AND fim IS NULL", params![t, id, n])?;
    } else if let Some(quem) = v["peer"].as_array() {
        let campo = |i: usize| texto(&json!({ "x": quem.get(i) }), "x", 80);
        let (programa, informado) = (campo(0), campo(1));
        let liberado: Option<String> = c.query_row("SELECT u.nome FROM liberadas l JOIN usuarios u ON u.id=l.usuario WHERE l.computador=?1 AND l.conexao=?2",
            params![id, n], |l| l.get(0)).optional()?;
        // Clientes até a beta 0.8.0: o nome de quem entrou naquele programa ou, sem entrada, o que o programa informou.
        let nome = if liberado.is_some() { liberado.clone() } else { c.query_row(
            "SELECT u.nome FROM entradas e JOIN usuarios u ON u.id=e.usuario WHERE e.programa=?1 AND e.expira>?2 ORDER BY e.expira DESC LIMIT 1",
            params![programa, t], |l| l.get(0)).optional()? };
        let ja = c.query_row("SELECT 1 FROM conexoes WHERE computador=?1 AND conexao=?2 AND fim IS NULL", params![id, n], |_| Ok(())).optional()?;
        let cabe: bool = c.query_row(
            "SELECT (SELECT count(*) FROM conexoes WHERE computador=?1 AND fim IS NULL) < ?2
               AND (SELECT count(*) FROM conexoes WHERE computador=?1 AND inicio>?3) < iif(empresa IS NULL, ?5, ?4)
             FROM computadores WHERE id=?1", params![id, MAX_ABERTAS, t - 86400, MAX_POR_DIA, MAX_POR_DIA_SEM_EMPRESA], |l| l.get(0))?;
        if ja.is_none() && (cabe || liberado.is_some()) {
            c.execute("INSERT INTO conexoes (computador, conexao, tecnico, programa, tipo, inicio) VALUES (?1,?2,?3,?4,?5,?6)",
                params![id, n, nome.unwrap_or(informado), programa, v["type"].as_i64().unwrap_or(0), t])?;
            c.execute("DELETE FROM conexoes WHERE fim<?1", [t - 365 * 86400])?;
        }
    }
    Ok(())
}

// ---------------------------------------------------------------- entrada

struct Quem { id: i64, nome: String, usuario: String }
/// O que o técnico pode fazer. Conferido a cada pedido: mudar o perfil vale na hora.
struct Pode { perfil: Option<i64>, conectar: bool, editar: bool, servicos: bool, todas: bool }
const TUDO: Pode = Pode { perfil: None, conectar: true, editar: true, servicos: true, todas: true };

fn pode(c: &Connection, usuario: i64) -> Result<Pode, Erro> {
    Ok(c.query_row(
        "SELECT u.perfil, u.adm OR coalesce(p.conectar,0), u.adm OR coalesce(p.editar,0), u.adm OR coalesce(p.todas,0), u.adm OR coalesce(p.servicos,0)
         FROM usuarios u LEFT JOIN perfis p ON p.id=u.perfil WHERE u.id=?1",
        [usuario], |l| Ok(Pode { perfil: l.get(0)?, conectar: l.get(1)?, editar: l.get(2)?, todas: l.get(3)?, servicos: l.get(4)? }))?)
}

/// A pessoa pode abrir uma conexão com este computador agora? Um computador sem empresa é só do administrador.
fn pode_conectar(c: &Connection, usuario: i64, computador: &str) -> Result<bool, Erro> {
    Ok(c.query_row(
        "SELECT 1 FROM usuarios u JOIN computadores c ON c.id=?2 LEFT JOIN perfis p ON p.id=u.perfil
         WHERE u.id=?1 AND u.ativo=1 AND (u.adm=1 OR (p.conectar=1 AND c.empresa IS NOT NULL
           AND (p.todas=1 OR c.empresa IN (SELECT empresa FROM perfil_empresas WHERE perfil=p.id))))",
        params![usuario, computador], |_| Ok(())).optional()?.is_some())
}

fn em_sessao(c: &Connection, computador: &str) -> Result<bool, Erro> {
    Ok(c.query_row("SELECT 1 FROM conexoes x JOIN computadores c ON c.id=x.computador WHERE c.id=?1 AND x.fim IS NULL AND c.visto>=?2",
        params![computador, agora() - LIGADO], |_| Ok(())).optional()?.is_some())
}

fn quem(c: &Connection, token: &str, adm: bool) -> Result<Quem, Erro> {
    c.query_row(
        "SELECT u.id, u.nome, u.usuario FROM entradas e JOIN usuarios u ON u.id=e.usuario
         WHERE e.token=?1 AND e.adm=?2 AND e.expira>?3 AND u.ativo=1 AND (u.adm=1 OR ?2=0)",
        params![seguranca::resumo(token), adm, agora()],
        |l| Ok(Quem { id: l.get(0)?, nome: l.get(1)?, usuario: l.get(2)? }),
    ).optional()?.ok_or(Erro(StatusCode::UNAUTHORIZED, "Entre com o seu usuário.".into()))
}

async fn vaga(p: &Painel) -> Result<SemaphorePermit<'_>, Erro> {
    p.vagas.acquire().await.map_err(|_| Erro(StatusCode::SERVICE_UNAVAILABLE, "Tente de novo.".into()))
}

enum Entrada {
    Dentro { token: String, aparelho: String, segundos: i64, nome: String, usuario: String },
    /// A senha está certa e falta o código. No primeiro acesso, leva o que o autenticador precisa.
    FaltaCodigo(Value),
}

/// Confere usuário, senha e código do autenticador. Quem chama segura uma `vaga`.
/// `unico`: o pedido veio pela rede e só vale uma vez. Repetido, zeraria os erros e tiraria o técnico de dentro.
fn entrar(p: &Painel, v: &Value, adm: bool, de: IpAddr, unico: Option<[u8; 32]>) -> Result<Entrada, Erro> {
    let (usuario, senha) = (texto(v, "usuario", 60), v["senha"].as_str().unwrap_or(""));
    let t = agora();
    // Quem erra pela rede não bloqueia o administrador, que só entra por este computador.
    let tipo = if adm { "adm" } else { "tec" };
    let chaves = [format!("{tipo}:{}", usuario.to_lowercase()), format!("{tipo}:{de}")];
    if !p.tentativas.tentar(&chaves, t) {
        return Err(Erro(StatusCode::TOO_MANY_REQUESTS, "Muitas tentativas. Espere 15 minutos.".into()));
    }
    let achado: Option<(i64, String, String)> = {
        let c = p.banco.lock().unwrap();
        c.query_row("SELECT id, nome, senha FROM usuarios WHERE usuario=?1 AND ativo=1 AND (adm=1 OR ?2=0)", params![usuario, adm],
            |l| Ok((l.get(0)?, l.get(1)?, l.get(2)?))).optional()?
    };
    // Sem usuário, gasta o mesmo tempo: a demora não revela quais nomes existem.
    let vazia = "$argon2id$v=19$m=19456,t=2,p=1$AAAAAAAAAAAAAAAAAAAAAA$AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA";
    let certa = senha.len() <= 200 && seguranca::confere(senha, achado.as_ref().map_or(vazia, |x| &x.2));
    let recusa = || Erro(StatusCode::UNAUTHORIZED, "Usuário ou senha incorretos.".into());
    let (id, nome, guardada) = achado.filter(|_| certa).ok_or_else(recusa)?;
    let c = p.banco.lock().unwrap();
    // A senha pode ter sido trocada durante a conferência: a antiga não abre mais nada.
    let (segredo, ativo, ultimo): (Option<String>, bool, i64) = c.query_row(
        "SELECT codigo, codigo_ativo, codigo_passo FROM usuarios WHERE id=?1 AND senha=?2 AND ativo=1", params![id, guardada],
        |l| Ok((l.get(0)?, l.get(1)?, l.get(2)?))).optional()?.ok_or_else(recusa)?;
    c.execute("DELETE FROM aparelhos WHERE expira<=?1", [t])?;
    let mut aparelho = texto(v, "aparelho", 100);
    let confiavel: Option<i64> = c.query_row("SELECT expira FROM aparelhos WHERE token=?1 AND usuario=?2",
        params![seguranca::resumo(&aparelho), id], |l| l.get(0)).optional()?.filter(|_| ativo);
    let expira = match (confiavel, texto(v, "codigo", 12)) {
        (Some(e), _) => e,
        // Pedir o código não conta como erro, mas também não zera os erros anteriores.
        (None, digitado) if digitado.is_empty() => {
            let falha = || Erro(StatusCode::INTERNAL_SERVER_ERROR, "Tente de novo.".into());
            p.tentativas.devolver(&chaves);
            if ativo { return Ok(Entrada::FaltaCodigo(json!({ "falta": "codigo" }))); }
            // Um segredo novo a cada vez: quem só sabe a senha não fica com o que a pessoa certa vai cadastrar.
            let s = codigo::novo_segredo().ok_or_else(falha)?;
            c.execute("UPDATE usuarios SET codigo=?1 WHERE id=?2", params![s, id])?;
            let endereco = codigo::endereco(&usuario, &s);
            let (lado, qr) = codigo::qr(&endereco).ok_or_else(falha)?;
            return Ok(Entrada::FaltaCodigo(json!({ "falta": "cadastro", "segredo": s, "endereco": endereco, "lado": lado, "qr": qr })));
        }
        (None, digitado) => {
            let passo = segredo.and_then(|s| codigo::conferir(&s, &digitado, t, ultimo)).ok_or(Erro(StatusCode::UNAUTHORIZED,
                if ativo { "Código incorreto. Espere o próximo no aplicativo e confira se a hora do celular e a do servidor estão certas." }
                else { "Código incorreto. Se continuar, apague o MixRemote do aplicativo, volte, entre de novo e leia o novo código QR." }.into()))?;
            c.execute("UPDATE usuarios SET codigo_ativo=1, codigo_passo=?1 WHERE id=?2", params![passo, id])?;
            aparelho = seguranca::novo_token();
            let e = fim_do_dia(t);
            c.execute("INSERT INTO aparelhos (token, usuario, expira) VALUES (?1,?2,?3)", params![seguranca::resumo(&aparelho), id, e])?;
            e
        }
    };
    if let Some(u) = unico { uma_vez(&c, u, t)?; }
    p.tentativas.acertou(&chaves);
    let token = seguranca::novo_token();
    // A entrada nunca dura mais que a confirmação do código.
    let segundos = if adm { (HORAS_ADM * 3600).min(expira - t) } else { expira - t };
    let programa = texto(v, "programa", 24);
    c.execute("DELETE FROM entradas WHERE expira<?1 OR (adm=0 AND programa=?2 AND programa<>'')", params![t, programa])?;
    c.execute("INSERT INTO entradas (token, usuario, adm, programa, expira) VALUES (?1,?2,?3,?4,?5)",
        params![seguranca::resumo(&token), id, adm, programa, t + segundos])?;
    c.execute("UPDATE usuarios SET visto=?1 WHERE id=?2", params![t, id])?;
    Ok(Entrada::Dentro { token, aparelho, segundos, nome, usuario })
}

/// Tira todas as entradas de uma pessoa, menos a de `fica`, e os computadores já confirmados.
fn derrubar(c: &Connection, id: i64, fica: &str) -> Result<(), Erro> {
    c.execute("DELETE FROM entradas WHERE usuario=?1 AND token<>?2", params![id, seguranca::resumo(fica)])?;
    c.execute("DELETE FROM aparelhos WHERE usuario=?1", [id])?;
    Ok(())
}

// ---------------------------------------------------------------- listas

fn empresas(c: &Connection, pode: &Pode) -> Result<Vec<Value>, Erro> {
    let mut b = c.prepare_cached("SELECT id, nome, observacao FROM empresas
        WHERE ?1 OR id IN (SELECT empresa FROM perfil_empresas WHERE perfil=?2) ORDER BY nome COLLATE NOCASE")?;
    let l = b.query_map(params![pode.todas, pode.perfil], |l| Ok(json!({ "id": l.get::<_, i64>(0)?, "nome": l.get::<_, String>(1)?, "observacao": l.get::<_, String>(2)? })))?;
    Ok(l.collect::<Result<_, _>>()?)
}

/// Os sem empresa só aparecem no painel (`tudo`).
fn computadores(c: &Connection, pode: &Pode, tudo: bool) -> Result<Vec<Value>, Erro> {
    let mut b = c.prepare_cached(
        "SELECT c.id, c.empresa, c.apelido, c.nome, c.usuario, c.sistema, c.processador, c.memoria, c.versao, c.ip, c.visto,
           (SELECT group_concat(DISTINCT x.tecnico) FROM conexoes x WHERE x.computador=c.id AND x.fim IS NULL), c.desempenho, c.chave IS NOT NULL
         FROM computadores c WHERE ?1 OR (c.empresa IS NOT NULL AND (?2 OR c.empresa IN (SELECT empresa FROM perfil_empresas WHERE perfil=?3))) ORDER BY coalesce(nullif(c.apelido,''), c.nome, c.id) COLLATE NOCASE")?;
    let t = agora();
    let l = b.query_map(params![tudo, pode.todas, pode.perfil], |l| {
        let visto: Option<i64> = l.get(10)?;
        let ligado = visto.is_some_and(|x| t - x <= LIGADO);
        let s = |i: usize| l.get::<_, String>(i);
        Ok(json!({ "id": s(0)?, "empresa": l.get::<_, Option<i64>>(1)?, "apelido": s(2)?, "nome": s(3)?, "usuario": s(4)?,
            "sistema": s(5)?, "processador": s(6)?, "memoria": s(7)?, "versao": s(8)?, "ip": s(9)?, "visto": visto,
            "ligado": ligado, "tecnico": l.get::<_, Option<String>>(11)?.filter(|_| ligado),
            "cifrado": l.get::<_, bool>(13)?, "desempenho": l.get::<_, Option<String>>(12)?.and_then(|x| serde_json::from_str::<Value>(&x).ok()) }))
    })?;
    Ok(l.collect::<Result<_, _>>()?)
}

// ---------------------------------------------------------------- MixRemote Técnico

/// Pedido cifrado do Técnico. A resposta volta cifrada para o mesmo programa, inclusive a de erro.
async fn tec(State(p): E, ConnectInfo(a): ConnectInfo<SocketAddr>, b: Bytes) -> R {
    let Some(x) = p.cofre.abrir(&b) else { return erro("Pedido inválido.") };
    let v = &x.pedido;
    let (acao, corpo, token) = (v["acao"].as_str().unwrap_or(""), &v["corpo"], v["token"].as_str().unwrap_or(""));
    let _vaga = if acao == "entrar" { Some(vaga(&p).await?) } else { None };
    let r = tokio::task::block_in_place(|| match acao {
        "entrar" => entrar(&p, corpo, false, ip(a), Some(x.unico)).map(|e| match e {
            Entrada::Dentro { token, aparelho, nome, usuario, .. } => json!({ "token": token, "aparelho": aparelho, "nome": nome, "usuario": usuario }),
            Entrada::FaltaCodigo(v) => v,
        }),
        "lista" => tec_lista(&p, token),
        "conectar" => tec_conectar(&p, token, corpo),
        "computador" => tec_computador(&p, token, corpo, x.unico),
        "empresa" => tec_empresa(&p, token, corpo, x.unico),
        "servicos" | "servico" => tec_servicos(&p, token, corpo, (acao == "servico").then_some(x.unico)),
        "sair" => p.banco.lock().unwrap().execute("DELETE FROM entradas WHERE token=?1 AND adm=0", [seguranca::resumo(token)])
            .map(|_| json!({})).map_err(Erro::from),
        _ => Err(Erro(StatusCode::NOT_FOUND, "Atualize o servidor do MixRemote.".into())),
    });
    let (s, v) = match r { Ok(v) => (200, v), Err(e) => (e.0.as_u16(), json!({ "erro": e.1 })) };
    x.responder(s, &v).map(IntoResponse::into_response).ok_or(Erro(StatusCode::INTERNAL_SERVER_ERROR, "Tente de novo.".into()))
}
/// Os programas até a beta 0.5.1 mandavam a senha sem cifrar.
async fn tec_antigo() -> R { Err(Erro(StatusCode::GONE, "Atualize o MixRemote Técnico deste computador.".into())) }

fn tec_lista(p: &Painel, token: &str) -> Result<Value, Erro> {
    let c = p.banco.lock().unwrap();
    let q = quem(&c, token, false)?;
    c.execute("UPDATE usuarios SET visto=?1 WHERE id=?2", params![agora(), q.id])?;
    let pode = pode(&c, q.id)?;
    Ok(json!({ "nome": q.nome, "usuario": q.usuario, "agora": agora(), "pode": { "conectar": pode.conectar, "editar": pode.editar, "servicos": pode.servicos },
        "empresas": empresas(&c, &pode)?, "computadores": computadores(&c, &pode, false)? }))
}
/// Quem gravou o pedido na rede não consegue ler, mas poderia mandar de novo.
/// Fica no banco, para valer também depois de reiniciar, enquanto a entrada usada no pedido puder estar aberta.
fn uma_vez(c: &Connection, unico: [u8; 32], t: i64) -> Result<(), Erro> {
    c.execute("DELETE FROM pedidos_feitos WHERE em<?1", [t - 3 * 86400])?;
    if c.execute("INSERT OR IGNORE INTO pedidos_feitos (unico, em) VALUES (?1, ?2)", params![&unico[..], t])? == 0 { return erro("Pedido repetido."); }
    Ok(())
}
/// Bilhete para uma conexão. Um pedido repetido não serve a ninguém: a resposta só abre no programa que pediu.
fn tec_conectar(p: &Painel, token: &str, v: &Value) -> Result<Value, Erro> {
    let c = p.banco.lock().unwrap();
    let (q, id, t) = (quem(&c, token, false)?, texto(v, "id", 24), agora());
    if !pode_conectar(&c, q.id, &id)? {
        return Err(Erro(StatusCode::FORBIDDEN, "O seu perfil não permite conectar neste computador, ou ele ainda não está em uma empresa. Fale com o administrador.".into()));
    }
    let bilhete = p.bilhetes.novo(&id, q.id, t).ok_or(Erro(StatusCode::TOO_MANY_REQUESTS, "Muitos pedidos ao mesmo tempo. Espere um minuto.".into()))?;
    c.execute("UPDATE usuarios SET visto=?1 WHERE id=?2", params![t, q.id])?;
    Ok(json!({ "bilhete": bilhete }))
}
/// `mudar`: iniciar, parar ou reiniciar um serviço. Sem ele, só mostra a lista.
fn tec_servicos(p: &Painel, token: &str, v: &Value, mudar: Option<[u8; 32]>) -> Result<Value, Erro> {
    let c = p.banco.lock().unwrap();
    let q = quem(&c, token, false)?;
    let pode = pode(&c, q.id)?;
    let id = texto(v, "id", 24);
    let ve = c.query_row("SELECT 1 FROM computadores WHERE id=?1 AND empresa IS NOT NULL AND (?2 OR empresa IN (SELECT empresa FROM perfil_empresas WHERE perfil=?3))",
        params![id, pode.todas, pode.perfil], |_| Ok(())).optional()?;
    if ve.is_none() { return erro("Esse computador não está mais na sua lista."); }
    let Some(unico) = mudar else { return ver_servicos(p, &c, &id) };
    if !pode.servicos { return Err(Erro(StatusCode::FORBIDDEN, "O seu perfil não permite mexer em serviços.".into())); }
    uma_vez(&c, unico, agora())?;
    pedir_servico(p, &c, v, &q.nome)
}
/// Nome e empresa do computador, por quem tem essa permissão e só dentro das empresas que vê.
/// Cadastra ou edita uma empresa. Apagar é só do administrador, no painel.
fn tec_empresa(p: &Painel, token: &str, v: &Value, unico: [u8; 32]) -> Result<Value, Erro> {
    let c = p.banco.lock().unwrap();
    let pode = pode(&c, quem(&c, token, false)?.id)?;
    if !pode.editar { return Err(Erro(StatusCode::FORBIDDEN, "O seu perfil não permite mudar empresas.".into())); }
    let (nome, obs) = (texto(v, "nome", 80), texto(v, "observacao", 400));
    if nome.is_empty() { return erro("Escreva o nome da empresa."); }
    uma_vez(&c, unico, agora())?;
    let aviso = |e| repetido(e, "Já existe uma empresa com esse nome. Se ela não aparece para você, fale com o administrador.");
    if let Some(id) = v["id"].as_i64() {
        let n = c.execute("UPDATE empresas SET nome=?1, observacao=?2 WHERE id=?3 AND (?4 OR id IN (SELECT empresa FROM perfil_empresas WHERE perfil=?5))",
            params![nome, obs, id, pode.todas, pode.perfil]).map_err(aviso)?;
        if n == 0 { return erro("Essa empresa não está mais na sua lista."); }
        return Ok(json!({ "id": id }));
    }
    let x = c.unchecked_transaction()?;
    x.execute("INSERT INTO empresas (nome, observacao) VALUES (?1, ?2)", params![nome, obs]).map_err(aviso)?;
    let id = x.last_insert_rowid();
    // Quem só vê algumas empresas passa a ver também a que criou, junto com os colegas do mesmo perfil.
    if !pode.todas { x.execute("INSERT INTO perfil_empresas (perfil, empresa) VALUES (?1, ?2)", params![pode.perfil, id])?; }
    x.commit()?;
    Ok(json!({ "id": id }))
}
fn tec_computador(p: &Painel, token: &str, v: &Value, unico: [u8; 32]) -> Result<Value, Erro> {
    let c = p.banco.lock().unwrap();
    let pode = pode(&c, quem(&c, token, false)?.id)?;
    if !pode.editar { return Err(Erro(StatusCode::FORBIDDEN, "O seu perfil não permite mudar o computador.".into())); }
    uma_vez(&c, unico, agora())?;
    if v["novo"] == true {
        let id = texto(v, "id", 24).replace(' ', "");
        if !id_valido(&id) { return erro("O ID é o número que aparece no MixRemote Cliente."); }
        let empresa = v["empresa"].as_i64();
        let ve = |e: i64| c.query_row("SELECT 1 FROM empresas WHERE id=?1 AND (?2 OR id IN (SELECT empresa FROM perfil_empresas WHERE perfil=?3))",
            params![e, pode.todas, pode.perfil], |_| Ok(())).optional().map(|x| x.is_some());
        let Some(empresa) = empresa else { return erro("Escolha a empresa do computador.") };
        if !ve(empresa)? { return erro("Essa empresa não está mais na sua lista."); }
        if c.query_row("SELECT 1 FROM excluidos WHERE id=?1", [&id], |_| Ok(())).optional()?.is_some() { return erro("O administrador excluiu esse computador. Só ele pode cadastrar de novo."); }
        // O Cliente que apareceu sozinho ainda está sem empresa: o técnico só completa. O que já tem empresa não muda por aqui.
        let n = c.execute("INSERT INTO computadores (id, apelido, empresa, criado) VALUES (?1,?2,?3,?4)
            ON CONFLICT(id) DO UPDATE SET apelido=coalesce(nullif(excluded.apelido,''), apelido), empresa=excluded.empresa WHERE computadores.empresa IS NULL",
            params![id, texto(v, "apelido", 80), empresa, agora()])?;
        if n > 0 { return Ok(json!({})); }
        let (dono, onde): (i64, String) = c.query_row("SELECT e.id, e.nome FROM computadores c JOIN empresas e ON e.id=c.empresa WHERE c.id=?1", [&id], |l| Ok((l.get(0)?, l.get(1)?)))?;
        return Err(Erro(StatusCode::BAD_REQUEST, if ve(dono)? { format!("Esse computador já está cadastrado em {onde}. Edite por lá.") }
            else { "Esse computador já está cadastrado em uma empresa que você não vê. Fale com o administrador.".into() }));
    }
    let n = c.execute(
        "UPDATE computadores SET apelido=?1, empresa=?2 WHERE id=?3 AND empresa IS NOT NULL AND EXISTS (SELECT 1 FROM empresas WHERE id=?2)
           AND (?4 OR (empresa IN (SELECT empresa FROM perfil_empresas WHERE perfil=?5) AND ?2 IN (SELECT empresa FROM perfil_empresas WHERE perfil=?5)))",
        params![texto(v, "apelido", 80), v["empresa"].as_i64(), texto(v, "id", 24), pode.todas, pode.perfil])?;
    if n == 0 { return erro("Esse computador ou essa empresa não está mais na sua lista."); }
    Ok(json!({}))
}

// ---------------------------------------------------------------- administração

/// Só o navegador deste computador, e só a partir da própria página: outro site aberto aqui não consegue mandar pedidos.
fn daqui(a: SocketAddr, h: &HeaderMap, pedido: bool) -> Result<(), Erro> {
    let host = h.get(header::HOST).and_then(|v| v.to_str().ok()).unwrap_or("");
    let nome = host.rsplit_once(':').map_or(host, |x| x.0);
    let certo = ip(a).is_loopback() && matches!(nome, "localhost" | "127.0.0.1" | "[::1]") && (!pedido || h.contains_key("x-mixremote"));
    if certo { Ok(()) } else { Err(Erro(StatusCode::FORBIDDEN, "O painel só abre no computador do servidor.".into())) }
}
fn cookie(h: &HeaderMap, nome: &str) -> String {
    h.get(header::COOKIE).and_then(|v| v.to_str().ok()).unwrap_or("").split(';')
        .find_map(|x| x.trim().strip_prefix(nome)?.strip_prefix('=')).unwrap_or("").to_owned()
}
fn com_cookies(v: Value, cookies: &[(&str, &str, i64)]) -> R {
    let mut r = axum::Json(v).into_response();
    for (nome, valor, segundos) in cookies {
        if let Ok(x) = HeaderValue::from_str(&format!("{nome}={valor}; HttpOnly; SameSite=Strict; Path=/adm; Max-Age={segundos}")) {
            r.headers_mut().append(header::SET_COOKIE, x);
        }
    }
    Ok(r)
}
fn entrada_adm(e: Entrada) -> R {
    match e {
        Entrada::Dentro { token, aparelho, segundos, nome, .. } =>
            com_cookies(json!({ "nome": nome }), &[("mix", &token, segundos), ("mix-aparelho", &aparelho, 2 * 86400)]),
        Entrada::FaltaCodigo(v) => ok(v),
    }
}
fn senha_boa(s: &str) -> Result<(), Erro> {
    if s.chars().count() < 10 { return erro("A senha precisa ter pelo menos 10 caracteres."); }
    if s.len() > 200 { return erro("Senha longa demais."); }
    Ok(())
}
fn repetido(e: rusqlite::Error, aviso: &str) -> Erro {
    match &e {
        rusqlite::Error::SqliteFailure(f, _) if f.code == rusqlite::ErrorCode::ConstraintViolation => Erro(StatusCode::BAD_REQUEST, aviso.into()),
        _ => e.into(),
    }
}

async fn adm(State(p): E, ConnectInfo(a): ConnectInfo<SocketAddr>, Path(acao): Path<String>, h: HeaderMap, b: Bytes) -> R {
    daqui(a, &h, true)?;
    let mut v = if b.is_empty() { json!({}) } else { corpo(&b)? };
    if v.is_object() { v["aparelho"] = json!(cookie(&h, "mix-aparelho")); }
    let _vaga = if matches!(acao.as_str(), "entrar" | "criar") { Some(vaga(&p).await?) } else { None };
    tokio::task::block_in_place(|| adm_acao(&p, &acao, &v, &cookie(&h, "mix"), ip(a)))
}

fn adm_acao(p: &Painel, acao: &str, v: &Value, token: &str, de: IpAddr) -> R {
    let sem_adm = || -> Result<bool, Erro> {
        Ok(p.banco.lock().unwrap().query_row("SELECT count(*)=0 FROM usuarios WHERE adm=1", [], |l| l.get(0))?)
    };
    match acao {
        "estado" => {
            let primeira = sem_adm()?;
            let q = quem(&p.banco.lock().unwrap(), token, true).ok();
            return ok(json!({ "primeira": primeira, "nome": q.map(|q| q.nome) }));
        }
        "criar" => {
            let (nome, usuario, senha) = (texto(v, "nome", 60), texto(v, "usuario", 60), v["senha"].as_str().unwrap_or(""));
            if nome.is_empty() || usuario.is_empty() { return erro("Preencha o nome e o usuário."); }
            senha_boa(senha)?;
            let s = seguranca::embaralhar(senha).ok_or(Erro(StatusCode::INTERNAL_SERVER_ERROR, "Tente de novo.".into()))?;
            // Uma instrução só: dois pedidos ao mesmo tempo não criam dois administradores.
            let n = p.banco.lock().unwrap().execute(
                "INSERT INTO usuarios (nome, usuario, senha, adm) SELECT ?1,?2,?3,1 WHERE NOT EXISTS (SELECT 1 FROM usuarios WHERE adm=1)",
                params![nome, usuario, s]).map_err(|e| repetido(e, "Já existe esse usuário."))?;
            if n == 0 { return erro("O administrador já foi criado."); }
            return entrada_adm(entrar(p, v, true, de, None)?);
        }
        "entrar" => return entrada_adm(entrar(p, v, true, de, None)?),
        _ => {}
    }

    let c = p.banco.lock().unwrap();
    let eu = quem(&c, token, true)?;
    let numero = |campo: &str| v[campo].as_i64();
    match acao {
        "sair" => {
            c.execute("DELETE FROM entradas WHERE token=?1", [seguranca::resumo(token)])?;
            return com_cookies(json!({}), &[("mix", "", 0)]);
        }
        "tudo" => {
            let mut b = c.prepare_cached("SELECT id, nome, usuario, adm, ativo, visto, perfil, codigo_ativo FROM usuarios ORDER BY nome COLLATE NOCASE")?;
            let usuarios: Vec<Value> = b.query_map([], |l| Ok(json!({ "id": l.get::<_, i64>(0)?, "nome": l.get::<_, String>(1)?,
                "usuario": l.get::<_, String>(2)?, "adm": l.get::<_, bool>(3)?, "ativo": l.get::<_, bool>(4)?, "visto": l.get::<_, Option<i64>>(5)?,
                "perfil": l.get::<_, Option<i64>>(6)?, "codigo": l.get::<_, bool>(7)? })))?.collect::<Result<_, _>>()?;
            let mut b = c.prepare_cached(
                "SELECT id, nome, conectar, editar, todas, servicos, (SELECT json_group_array(empresa) FROM perfil_empresas WHERE perfil=perfis.id) FROM perfis ORDER BY nome COLLATE NOCASE")?;
            let perfis: Vec<Value> = b.query_map([], |l| Ok(json!({ "id": l.get::<_, i64>(0)?, "nome": l.get::<_, String>(1)?, "conectar": l.get::<_, bool>(2)?,
                "editar": l.get::<_, bool>(3)?, "todas": l.get::<_, bool>(4)?, "servicos": l.get::<_, bool>(5)?, "empresas": serde_json::from_str::<Value>(&l.get::<_, String>(6)?).unwrap_or_default() })))?
                .collect::<Result<_, _>>()?;
            let mut computadores = computadores(&c, &TUDO, true)?;
            for x in &mut computadores { x["troca"] = p.trocas.ver(x["id"].as_str().unwrap_or(""), agora()); }
            return ok(json!({ "eu": eu.id, "nome": eu.nome, "agora": agora(), "versao": env!("CARGO_PKG_VERSION"),
                "empresas": empresas(&c, &TUDO)?, "computadores": computadores, "usuarios": usuarios, "perfis": perfis }));
        }
        "historico" => {
            // Os sem empresa mandam avisos sem ninguém ter conferido: no máximo 100, para não esconder os atendimentos.
            let mut b = c.prepare_cached(
                "SELECT x.computador, coalesce(nullif(c.apelido,''), nullif(c.nome,''), c.id), e.nome, x.tecnico, x.tipo, x.inicio, x.fim
                 FROM conexoes x JOIN computadores c ON c.id=x.computador LEFT JOIN empresas e ON e.id=c.empresa
                 WHERE c.empresa IS NOT NULL OR x.id IN (SELECT y.id FROM conexoes y JOIN computadores z ON z.id=y.computador WHERE z.empresa IS NULL ORDER BY y.inicio DESC LIMIT 100)
                 ORDER BY x.inicio DESC LIMIT 500")?;
            let l: Vec<Value> = b.query_map([], |l| Ok(json!({ "computador": l.get::<_, String>(0)?, "nome": l.get::<_, String>(1)?,
                "empresa": l.get::<_, Option<String>>(2)?, "tecnico": l.get::<_, String>(3)?, "tipo": l.get::<_, i64>(4)?,
                "inicio": l.get::<_, i64>(5)?, "fim": l.get::<_, Option<i64>>(6)? })))?.collect::<Result<_, _>>()?;
            return ok(json!(l));
        }
        "servicos" => {
            let id = texto(v, "id", 24);
            if c.query_row("SELECT 1 FROM computadores WHERE id=?1", [&id], |_| Ok(())).optional()?.is_none() { return erro("Esse computador não está mais no painel."); }
            return ok(ver_servicos(p, &c, &id)?);
        }
        "servico" => return ok(pedir_servico(p, &c, v, &eu.nome)?),
        "acoes" => {
            vencer(p, &c, agora())?;
            let mut b = c.prepare_cached(
                "SELECT coalesce(nullif(c.apelido,''), nullif(c.nome,''), c.id), e.nome, x.quem, x.servico, x.fazer, x.inicio, x.fim, x.certo, x.resultado
                 FROM acoes x JOIN computadores c ON c.id=x.computador LEFT JOIN empresas e ON e.id=c.empresa ORDER BY x.id DESC LIMIT 500")?;
            let l: Vec<Value> = b.query_map([], |l| Ok(json!({ "nome": l.get::<_, String>(0)?, "empresa": l.get::<_, Option<String>>(1)?, "quem": l.get::<_, String>(2)?,
                "servico": l.get::<_, String>(3)?, "fazer": l.get::<_, String>(4)?, "inicio": l.get::<_, i64>(5)?, "fim": l.get::<_, Option<i64>>(6)?,
                "certo": l.get::<_, bool>(7)?, "resultado": l.get::<_, String>(8)? })))?.collect::<Result<_, _>>()?;
            return ok(json!(l));
        }
        "empresa" => {
            let (nome, obs) = (texto(v, "nome", 80), texto(v, "observacao", 400));
            if nome.is_empty() { return erro("Escreva o nome da empresa."); }
            let n = match numero("id") {
                Some(id) => c.execute("UPDATE empresas SET nome=?1, observacao=?2 WHERE id=?3", params![nome, obs, id]),
                None => c.execute("INSERT INTO empresas (nome, observacao) VALUES (?1, ?2)", params![nome, obs]),
            }.map_err(|e| repetido(e, "Já existe uma empresa com esse nome."))?;
            if n == 0 { return erro("Essa empresa não existe mais."); }
        }
        "empresa-apagar" => { c.execute("DELETE FROM empresas WHERE id=?1", [numero("id")])?; }
        "computador" => {
            let id = texto(v, "id", 24).replace(' ', "");
            if !id_valido(&id) { return erro("O ID é o número que aparece no MixRemote Cliente."); }
            let empresa = numero("empresa");
            if let Some(e) = empresa {
                if c.query_row("SELECT 1 FROM empresas WHERE id=?1", [e], |_| Ok(())).optional()?.is_none() { return erro("Essa empresa não existe mais."); }
            }
            if v["novo"] == true {
                c.execute("INSERT INTO computadores (id, criado) VALUES (?1, ?2)", params![id, agora()]).map_err(|e| repetido(e, "Esse ID já está cadastrado."))?;
                c.execute("DELETE FROM excluidos WHERE id=?1", [&id])?; // volta a valer
            }
            let n = c.execute("UPDATE computadores SET apelido=?1, empresa=?2 WHERE id=?3", params![texto(v, "apelido", 80), empresa, id])?;
            if n == 0 { return erro("Esse computador não está mais no painel."); }
        }
        "computador-apagar" => {
            let id = texto(v, "id", 24);
            if em_sessao(&c, &id)? { return erro("Há um técnico conectado. Encerre a sessão antes de excluir."); }
            let x = c.unchecked_transaction()?;
            if v["bloquear"] == true {
                x.execute("INSERT OR REPLACE INTO excluidos (id, uuid, em) SELECT id, uuid, ?2 FROM computadores WHERE id=?1", params![id, agora()])?;
            }
            x.execute("DELETE FROM computadores WHERE id=?1", [&id])?;
            x.commit()?;
            // O número do pedido apagado pode voltar em outro computador.
            p.servicos.esquecer(&id);
            p.trocas.esquecer(&id);
        }
        "computador-id" => {
            let (id, novo, t) = (texto(v, "id", 24), texto(v, "novo", 24).replace(' ', ""), agora());
            if !trocas::novo_valido(&novo) { return erro("Use de 6 a 10 números, sem começar com zero."); }
            let pc = c.query_row("SELECT uuid, coalesce(visto,0), chave IS NOT NULL FROM computadores WHERE id=?1", [&id], |l| Ok((l.get::<_, String>(0)?, l.get::<_, i64>(1)?, l.get::<_, bool>(2)?))).optional()?;
            let Some((uuid, visto, assina)) = pc else { return erro("Esse computador não está mais no painel.") };
            if novo == id { return erro("Esse já é o ID deste computador."); }
            if p.trocas.ocupado(&id, t) || p.trocas.ocupado(&novo, t) { return erro("Já há uma troca em andamento com esse ID. Espere terminar."); }
            let dono: Option<String> = c.query_row("SELECT coalesce(nullif(apelido,''), nullif(nome,''), id) FROM computadores WHERE id=?1", [&novo], |l| l.get(0)).optional()?;
            if let Some(dono) = dono { return Err(Erro(StatusCode::BAD_REQUEST, format!("Esse ID já é do computador {dono}."))); }
            // Cadastrado à mão e nunca visto: só o cadastro muda.
            if uuid.is_empty() { banco::trocar_id(&c, &id, &novo)?; return ok(json!({ "feito": true })); }
            if !assina { return erro("Atualize o MixRemote Cliente deste computador antes de trocar o ID."); }
            if visto < t - LIGADO { return erro("O computador precisa estar ligado para trocar o ID."); }
            if em_sessao(&c, &id)? { return erro("Há um técnico conectado. Encerre a sessão antes de trocar o ID."); }
            if p.servicos.ocupado(&id) { return erro("Há um pedido de serviço em andamento neste computador. Espere terminar."); }
            p.trocas.pedir(&id, &novo, t);
        }
        "encerrar" => { c.execute("UPDATE computadores SET encerrar=1 WHERE id=?1", [texto(v, "id", 24)])?; }
        "perfil" => {
            let nome = texto(v, "nome", 40);
            if nome.is_empty() { return erro("Escreva o nome do perfil."); }
            let (conectar, editar, servicos, todas) = (v["conectar"] == true, v["editar"] == true, v["servicos"] == true, v["todas"] == true);
            let marcadas: Vec<i64> = v["empresas"].as_array().map(|l| l.iter().filter_map(Value::as_i64).collect()).unwrap_or_default();
            if !todas && marcadas.is_empty() { return erro("Marque pelo menos uma empresa, ou \"Ver todas as empresas\"."); }
            // Se algo falhar no meio, nada muda.
            let x = c.unchecked_transaction()?;
            let aviso = |e| repetido(e, "Já existe um perfil com esse nome.");
            let id = match numero("id") {
                Some(id) => {
                    if x.execute("UPDATE perfis SET nome=?1, conectar=?2, editar=?3, todas=?4, servicos=?5 WHERE id=?6", params![nome, conectar, editar, todas, servicos, id]).map_err(aviso)? == 0 {
                        return erro("Esse perfil não existe mais.");
                    }
                    id
                }
                None => {
                    x.execute("INSERT INTO perfis (nome, conectar, editar, todas, servicos) VALUES (?1,?2,?3,?4,?5)", params![nome, conectar, editar, todas, servicos]).map_err(aviso)?;
                    x.last_insert_rowid()
                }
            };
            x.execute("DELETE FROM perfil_empresas WHERE perfil=?1", [id])?;
            if !todas {
                for e in marcadas { x.execute("INSERT OR IGNORE INTO perfil_empresas SELECT ?1, id FROM empresas WHERE id=?2", params![id, e])?; }
            }
            x.commit()?;
        }
        "perfil-apagar" => {
            c.execute("DELETE FROM perfis WHERE id=?1", [numero("id")]).map_err(|e| repetido(e, "Há técnicos com esse perfil. Troque o perfil deles antes."))?;
        }
        "usuario" => {
            let (nome, usuario, senha) = (texto(v, "nome", 60), texto(v, "usuario", 60), v["senha"].as_str().unwrap_or(""));
            if nome.is_empty() || usuario.is_empty() { return erro("Preencha o nome e o usuário."); }
            let ativo = v["ativo"] != false;
            let s = if senha.is_empty() { None } else {
                senha_boa(senha)?;
                Some(seguranca::embaralhar(senha).ok_or(Erro(StatusCode::INTERNAL_SERVER_ERROR, "Tente de novo.".into()))?)
            };
            let aviso = |e| repetido(e, "Já existe esse usuário.");
            let perfil = numero("perfil");
            if c.query_row("SELECT 1 FROM perfis WHERE id=?1", [perfil], |_| Ok(())).optional()?.is_none() && numero("id") != Some(eu.id) {
                return erro("Escolha o perfil do técnico.");
            }
            match numero("id") {
                Some(id) => {
                    if id == eu.id && !ativo { return erro("Você não pode desativar o seu próprio usuário."); }
                    let n = c.execute("UPDATE usuarios SET nome=?1, usuario=?2, ativo=?3, senha=coalesce(?4, senha), perfil=iif(adm, NULL, ?6) WHERE id=?5", params![nome, usuario, ativo, s, id, perfil]).map_err(aviso)?;
                    if n == 0 { return erro("Esse técnico não existe mais."); }
                    // Senha nova ou acesso desativado: quem estava dentro precisa entrar de novo.
                    if s.is_some() || !ativo {
                        derrubar(&c, id, token)?;
                    }
                }
                None => {
                    let Some(s) = s else { return erro("Crie uma senha para o técnico.") };
                    c.execute("INSERT INTO usuarios (nome, usuario, senha, perfil) VALUES (?1,?2,?3,?4)", params![nome, usuario, s, perfil]).map_err(aviso)?;
                }
            }
        }
        // Celular perdido ou trocado: a pessoa cadastra o autenticador de novo na próxima entrada.
        "usuario-codigo" => {
            let Some(id) = numero("id") else { return erro("Pedido inválido.") };
            c.execute("UPDATE usuarios SET codigo=NULL, codigo_ativo=0, codigo_passo=0 WHERE id=?1", [id])?;
            derrubar(&c, id, token)?;
        }
        // Computador do técnico roubado ou invadido: sai de tudo, inclusive das conexões abertas, em poucos segundos.
        "usuario-cortar" => {
            let Some(id) = numero("id").filter(|id| *id != eu.id) else { return erro("Você não pode cortar o seu próprio acesso.") };
            if c.execute("UPDATE usuarios SET ativo=0 WHERE id=?1", [id])? == 0 { return erro("Esse técnico não existe mais."); }
            derrubar(&c, id, token)?;
        }
        "usuario-apagar" => {
            if numero("id") == Some(eu.id) { return erro("Você não pode apagar o seu próprio usuário."); }
            // O número pode voltar em um técnico novo: as conexões abertas deste não passam para ele.
            c.execute("UPDATE liberadas SET usuario=0 WHERE usuario=?1", [numero("id")])?;
            c.execute("DELETE FROM usuarios WHERE id=?1", [numero("id")])?;
        }
        _ => return Err(Erro(StatusCode::NOT_FOUND, "Não existe.".into())),
    }
    ok(json!({}))
}

// ---------------------------------------------------------------- página

async fn pagina(ConnectInfo(a): ConnectInfo<SocketAddr>, h: HeaderMap) -> Response {
    if daqui(a, &h, false).is_err() {
        return (StatusCode::FORBIDDEN, Html("<!doctype html><meta charset=utf-8><title>MixRemote</title><p style='font:16px sans-serif;margin:40px'>O painel do MixRemote só abre no computador do servidor.")).into_response();
    }
    Html(include_str!("../pagina/painel.html")).into_response()
}
async fn arquivo(Path(nome): Path<String>) -> Response {
    let (tipo, b): (&str, &'static [u8]) = match nome.as_str() {
        "painel.js" => return ([(header::CONTENT_TYPE, "text/javascript; charset=utf-8")], include_str!("../pagina/painel.js").replace("{versao}", env!("CARGO_PKG_VERSION"))).into_response(),
        "painel.css" => ("text/css; charset=utf-8", include_bytes!("../pagina/painel.css")),
        "logo.png" => ("image/png", include_bytes!("../pagina/logo.png")),
        "alata.woff2" => ("font/woff2", include_bytes!("../pagina/alata.woff2")),
        "instrument-sans.woff2" => ("font/woff2", include_bytes!("../pagina/instrument-sans.woff2")),
        "spline-sans-mono-500.woff2" => ("font/woff2", include_bytes!("../pagina/spline-sans-mono-500.woff2")),
        "spline-sans-mono-600.woff2" => ("font/woff2", include_bytes!("../pagina/spline-sans-mono-600.woff2")),
        "icones.svg" => ("image/svg+xml", include_bytes!("../pagina/icones.svg")),
        "licencas.txt" => ("text/plain; charset=utf-8", include_bytes!("../pagina/licencas.txt")),
        _ => return StatusCode::NOT_FOUND.into_response(),
    };
    ([(header::CONTENT_TYPE, tipo)], b).into_response()
}
async fn cabecalhos(r: axum::extract::Request, n: axum::middleware::Next) -> Response {
    // Os ícones são pedidos a cada mudança da tela: sem guardar, piscam.
    let guarda = if r.uri().path() == "/arquivos/icones.svg" { "private, max-age=600" } else { "no-store" };
    let mut r = n.run(r).await;
    for (k, v) in [
        ("content-security-policy", "default-src 'none'; script-src 'self'; style-src 'self'; img-src 'self' data:; font-src 'self'; connect-src 'self'; form-action 'none'; base-uri 'none'; frame-ancestors 'none'"),
        ("x-content-type-options", "nosniff"), ("referrer-policy", "no-referrer"), ("cache-control", guarda),
    ] { r.headers_mut().insert(k, HeaderValue::from_static(v)); }
    r
}

/// Para quando o administrador esquece a senha. Só roda com acesso à pasta de dados, que é protegida.
fn nova_senha(c: &Connection) -> Result<(String, String), String> {
    let (id, usuario): (i64, String) = c.query_row("SELECT id, usuario FROM usuarios WHERE adm=1 ORDER BY id LIMIT 1", [], |l| Ok((l.get(0)?, l.get(1)?)))
        .map_err(|_| "O administrador ainda não foi criado. Abra o painel para criar.".to_string())?;
    let senha: String = seguranca::novo_token().chars().filter(char::is_ascii_alphanumeric).take(14).collect();
    let s = seguranca::embaralhar(&senha).ok_or("Tente de novo.")?;
    c.execute("UPDATE usuarios SET senha=?1, ativo=1, codigo=NULL, codigo_ativo=0, codigo_passo=0 WHERE id=?2", params![s, id]).map_err(|e| e.to_string())?;
    c.execute("DELETE FROM entradas WHERE usuario=?1", [id]).map_err(|e| e.to_string())?;
    c.execute("DELETE FROM aparelhos WHERE usuario=?1", [id]).map_err(|e| e.to_string())?;
    Ok((usuario, senha))
}

fn rotas(p: Arc<Painel>) -> Router {
    Router::new()
        .route("/", get(pagina))
        .route("/arquivos/{nome}", get(arquivo))
        .route("/api/heartbeat", post(sinal_aberto))
        .route("/api/sysinfo", post(dados_abertos))
        .route("/api/sysinfo_ver", post(|| async { "1" }))
        .route("/api/audit/{tipo}", post(conexao_aberta))
        .route("/api/cliente", post(cliente).layer(DefaultBodyLimit::max(512 * 1024)))
        .route("/tec/pedido", post(tec))
        .route("/tec/{acao}", get(tec_antigo).post(tec_antigo))
        .route("/adm/{acao}", post(adm))
        .layer(DefaultBodyLimit::max(64 * 1024))
        .layer(axum::middleware::from_fn(cabecalhos))
        .with_state(p)
}

#[tokio::main]
async fn main() {
    let banco = std::env::args().nth(1).unwrap_or_else(|| "painel.db".into());
    let porta: u16 = std::env::args().nth(2).and_then(|p| p.parse().ok()).unwrap_or(21114);
    let c = banco::abrir(&banco).unwrap_or_else(|e| panic!("não abriu {banco}: {e}"));
    if std::env::args().nth(2).as_deref() == Some("nova-senha") {
        match nova_senha(&c) {
            Ok((usuario, senha)) => println!("Usuário: {usuario}\nNova senha: {senha}\n\nEntre no painel e troque em Técnicos > Editar.\nO aplicativo autenticador é cadastrado de novo na próxima entrada."),
            Err(e) => { eprintln!("{e}"); std::process::exit(1) }
        }
        return;
    }
    let p = Arc::new(Painel { banco: Mutex::new(c), tentativas: Default::default(), vagas: Semaphore::new(MAX_CONFERENCIAS), cofre: cofre::Cofre::novo(&banco), servicos: Default::default(), bilhetes: Default::default(), trocas: Default::default() });
    let (copia, nome) = (p.clone(), banco.clone());
    std::thread::spawn(move || loop {
        if let Err(e) = banco::copiar(&copia.banco.lock().unwrap(), &nome) { eprintln!("cópia do cadastro: {e}"); }
        std::thread::sleep(std::time::Duration::from_secs(3600));
    });
    let ouvir = tokio::net::TcpListener::bind(("0.0.0.0", porta)).await.unwrap_or_else(|e| panic!("porta {porta}: {e}"));
    println!("Painel em http://localhost:{porta}");
    let r = rotas(p).into_make_service_with_connect_info::<SocketAddr>();
    // No Windows, "localhost" tenta primeiro o endereço IPv6.
    if let Ok(v6) = tokio::net::TcpListener::bind(("::1", porta)).await {
        let r = r.clone();
        tokio::spawn(async move { axum::serve(porta::Porta::nova(v6).tap_io(|_| {}), r).await });
    }
    // `tap_io` não faz nada: é o que entrega aos pedidos o endereço de quem ligou.
    axum::serve(porta::Porta::nova(ouvir).tap_io(|_| {}), r).await.unwrap_or_else(|e| panic!("o painel parou: {e}"));
}

#[cfg(test)]
mod testes {
    use super::*;
    /// O computador trocou de ID sem passar pelo painel (o servidor de IDs recusou o antigo, por exemplo).
    #[test]
    fn o_cadastro_acompanha_o_computador_que_mudou_de_id() {
        let nome = std::env::temp_dir().join(format!("troca-{}.db", std::process::id()));
        std::fs::remove_file(&nome).ok();
        let c = banco::abrir(nome.to_str().unwrap()).unwrap();
        c.execute_batch("INSERT INTO empresas (id, nome) VALUES (1,'Loja');
            INSERT INTO computadores (id, uuid, chave, vez, empresa, apelido, visto, criado) VALUES ('111111','u','k',5,1,'Caixa',1000,1);
            INSERT INTO conexoes (computador, conexao, inicio, fim) VALUES ('111111',1,1,2);").unwrap();
        let tr = trocas::Trocas::default();
        let v = |id: &str, vez: i64| json!({ "id": id, "uuid": "u", "vez": vez, "acao": "sinal" });
        let tenta = |v: &Value, k: &str, t: i64| com_outro_id(&c, &tr, v, k, t).ok().unwrap();
        assert!(matches!(tenta(&v("222222", 9), "outra", 1200), Outro::Nao), "outra chave não assume");
        assert!(matches!(tenta(&v("222222", 5), "k", 1200), Outro::Esperar), "aviso repetido não assume");
        assert!(matches!(tenta(&v("222222", 9), "k", 1010), Outro::Esperar), "o ID antigo ainda conta como ligado");
        c.execute("UPDATE computadores SET visto=1200", []).unwrap();
        assert!(matches!(tenta(&v("222222", 9), "k", 1200), Outro::Nao), "os dois continuam ligados: é uma cópia do Windows");
        assert!(matches!(tenta(&v("333333", 9), "k", 1300), Outro::Conhecido(_)));
        let l: (String, String, i64, i64) = c.query_row("SELECT id, apelido, empresa, (SELECT count(*) FROM conexoes WHERE computador='333333') FROM computadores", [], |l| Ok((l.get(0)?, l.get(1)?, l.get(2)?, l.get(3)?))).unwrap();
        assert_eq!(l, ("333333".into(), "Caixa".into(), 1, 1));
        drop(c);
        for fim in ["", "-wal", "-shm"] { std::fs::remove_file(format!("{}{fim}", nome.display())).ok(); }
    }
    #[test]
    fn o_codigo_vale_ate_a_madrugada() {
        // 22/12/2026 08:00, 23:59 e 03:00 em Brasília; a virada é às 07:00 UTC.
        let (oito, virada) = (1797937200, 1798009200);
        assert_eq!(super::fim_do_dia(oito), virada);
        assert_eq!(super::fim_do_dia(oito + 16 * 3600 - 60), virada);
        assert_eq!(super::fim_do_dia(oito + 19 * 3600), virada + 86400, "plantão perto da virada");
    }
}
