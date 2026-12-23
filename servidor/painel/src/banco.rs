//! Banco de dados do painel (SQLite).
use rusqlite::{params, Connection};
type Result<T, E = rusqlite::Error> = std::result::Result<T, E>;

const ESQUEMA: &str = "
CREATE TABLE IF NOT EXISTS usuarios (
  id INTEGER PRIMARY KEY, nome TEXT NOT NULL, usuario TEXT NOT NULL UNIQUE COLLATE NOCASE,
  senha TEXT NOT NULL, adm INTEGER NOT NULL DEFAULT 0, ativo INTEGER NOT NULL DEFAULT 1, visto INTEGER);
CREATE TABLE IF NOT EXISTS entradas (
  token TEXT PRIMARY KEY, usuario INTEGER NOT NULL REFERENCES usuarios(id) ON DELETE CASCADE,
  adm INTEGER NOT NULL, programa TEXT NOT NULL DEFAULT '', expira INTEGER NOT NULL);
CREATE TABLE IF NOT EXISTS empresas (
  id INTEGER PRIMARY KEY, nome TEXT NOT NULL UNIQUE COLLATE NOCASE, observacao TEXT NOT NULL DEFAULT '');
CREATE TABLE IF NOT EXISTS computadores (
  id TEXT PRIMARY KEY, uuid TEXT NOT NULL DEFAULT '', empresa INTEGER REFERENCES empresas(id) ON DELETE SET NULL,
  apelido TEXT NOT NULL DEFAULT '', nome TEXT NOT NULL DEFAULT '', usuario TEXT NOT NULL DEFAULT '',
  sistema TEXT NOT NULL DEFAULT '', processador TEXT NOT NULL DEFAULT '', memoria TEXT NOT NULL DEFAULT '',
  versao TEXT NOT NULL DEFAULT '', ip TEXT NOT NULL DEFAULT '', visto INTEGER, criado INTEGER NOT NULL,
  encerrar INTEGER NOT NULL DEFAULT 0);
CREATE TABLE IF NOT EXISTS conexoes (
  id INTEGER PRIMARY KEY, computador TEXT NOT NULL REFERENCES computadores(id) ON DELETE CASCADE,
  conexao INTEGER NOT NULL, tecnico TEXT NOT NULL DEFAULT '', programa TEXT NOT NULL DEFAULT '',
  tipo INTEGER NOT NULL DEFAULT 0, inicio INTEGER NOT NULL, fim INTEGER);
CREATE TABLE IF NOT EXISTS perfis (
  id INTEGER PRIMARY KEY, nome TEXT NOT NULL UNIQUE COLLATE NOCASE, conectar INTEGER NOT NULL DEFAULT 0,
  editar INTEGER NOT NULL DEFAULT 0, todas INTEGER NOT NULL DEFAULT 0);
CREATE TABLE IF NOT EXISTS perfil_empresas (
  perfil INTEGER NOT NULL REFERENCES perfis(id) ON DELETE CASCADE,
  empresa INTEGER NOT NULL REFERENCES empresas(id) ON DELETE CASCADE, PRIMARY KEY (perfil, empresa));
CREATE TABLE IF NOT EXISTS pedidos_feitos (unico BLOB PRIMARY KEY, em INTEGER NOT NULL) WITHOUT ROWID;
CREATE INDEX IF NOT EXISTS conexoes_abertas ON conexoes(computador) WHERE fim IS NULL;
CREATE INDEX IF NOT EXISTS conexoes_inicio ON conexoes(inicio);
";

/// Beta 0.6.0. Quem já era técnico continua vendo todas as empresas, no perfil Técnico.
const PERFIS: &str = "
BEGIN;
ALTER TABLE usuarios ADD COLUMN perfil INTEGER REFERENCES perfis(id) ON DELETE RESTRICT;
ALTER TABLE computadores ADD COLUMN desempenho TEXT;
INSERT INTO perfis (nome, conectar, editar, todas) VALUES ('Consulta',0,0,1), ('Técnico',1,0,1), ('Supervisor',1,1,1);
UPDATE usuarios SET perfil=(SELECT id FROM perfis WHERE nome='Técnico') WHERE adm=0;
DELETE FROM entradas WHERE adm=0; -- os acessos antigos passaram pela rede sem cifrar
PRAGMA user_version=1;
COMMIT;
";

/// Beta 0.7.0. `codigo` só vale depois de `codigo_ativo`; `codigo_passo` é o último usado.
/// `aparelhos`: onde a pessoa já digitou o código no prazo. Todos entram de novo.
const CODIGO: &str = "
BEGIN;
ALTER TABLE usuarios ADD COLUMN codigo TEXT;
ALTER TABLE usuarios ADD COLUMN codigo_ativo INTEGER NOT NULL DEFAULT 0;
ALTER TABLE usuarios ADD COLUMN codigo_passo INTEGER NOT NULL DEFAULT 0;
CREATE TABLE aparelhos (token TEXT PRIMARY KEY, usuario INTEGER NOT NULL REFERENCES usuarios(id) ON DELETE CASCADE, expira INTEGER NOT NULL);
DELETE FROM entradas;
PRAGMA user_version=2;
COMMIT;
";

/// Beta 0.8.0. Só o perfil Supervisor já começa podendo mexer em serviços.
const SERVICOS: &str = "
BEGIN;
ALTER TABLE perfis ADD COLUMN servicos INTEGER NOT NULL DEFAULT 0;
UPDATE perfis SET servicos=1 WHERE nome='Supervisor';
CREATE TABLE acoes (id INTEGER PRIMARY KEY, computador TEXT NOT NULL REFERENCES computadores(id) ON DELETE CASCADE,
  quem TEXT NOT NULL, servico TEXT NOT NULL, fazer TEXT NOT NULL, inicio INTEGER NOT NULL, fim INTEGER, certo INTEGER NOT NULL DEFAULT 0, resultado TEXT NOT NULL DEFAULT '');
CREATE INDEX acoes_inicio ON acoes(inicio);
PRAGMA user_version=3;
COMMIT;
";

/// Beta 0.9.0. `chave`: com ela gravada, o computador só fala cifrado e assinado. `vez`: último pedido aceito.
const ASSINADO: &str = "
BEGIN;
ALTER TABLE computadores ADD COLUMN chave TEXT;
ALTER TABLE computadores ADD COLUMN vez INTEGER NOT NULL DEFAULT 0;
PRAGMA user_version=4;
COMMIT;
";

/// Beta 0.10.0. `liberadas`: de quem é cada conexão aberta, para o histórico e para cortar na hora.
/// O código passa a ser diário: todos confirmam de novo.
const LIBERADAS: &str = "
BEGIN;
CREATE TABLE liberadas (computador TEXT NOT NULL REFERENCES computadores(id) ON DELETE CASCADE,
  conexao INTEGER NOT NULL, usuario INTEGER NOT NULL, em INTEGER NOT NULL, PRIMARY KEY (computador, conexao)) WITHOUT ROWID;
DELETE FROM aparelhos;
DELETE FROM entradas;
PRAGMA user_version=5;
COMMIT;
";

/// Beta 0.11.0. Os técnicos passam a cadastrar e editar empresas e computadores. O administrador pode desligar no perfil.
const CADASTRO: &str = "
BEGIN;
UPDATE perfis SET editar=1 WHERE nome='Técnico' AND conectar=1;
PRAGMA user_version=6;
COMMIT;
";

/// Beta 0.12.0. Computadores que o administrador excluiu e que não podem voltar sozinhos.
const EXCLUIDOS: &str = "
BEGIN;
CREATE TABLE excluidos (id TEXT PRIMARY KEY, uuid TEXT NOT NULL, em INTEGER NOT NULL) WITHOUT ROWID;
PRAGMA user_version=7;
COMMIT;
";

/// Beta 0.13.0. CNPJ (14 letras e números, sem pontos) e servidor da empresa, para a busca.
const CNPJ: &str = "
BEGIN;
ALTER TABLE empresas ADD COLUMN cnpj TEXT NOT NULL DEFAULT '';
ALTER TABLE empresas ADD COLUMN servidor TEXT NOT NULL DEFAULT '';
CREATE UNIQUE INDEX empresas_cnpj ON empresas(cnpj) WHERE cnpj<>'';
PRAGMA user_version=8;
COMMIT;
";

/// O cadastro, o histórico e as conexões do computador passam para o ID novo.
pub fn trocar_id(c: &Connection, de: &str, para: &str) -> Result<()> {
    let x = c.unchecked_transaction()?;
    x.execute_batch("PRAGMA defer_foreign_keys=ON")?;
    x.execute("UPDATE computadores SET id=?2 WHERE id=?1", [de, para])?;
    for tabela in ["conexoes", "acoes", "liberadas"] { x.execute(&format!("UPDATE {tabela} SET computador=?2 WHERE computador=?1"), [de, para])?; }
    x.commit()
}

pub fn abrir(caminho: &str) -> Result<Connection> {
    let c = Connection::open(caminho)?;
    c.execute_batch("PRAGMA journal_mode=WAL; PRAGMA foreign_keys=ON; PRAGMA synchronous=NORMAL; PRAGMA busy_timeout=5000;")?;
    c.execute_batch(ESQUEMA)?;
    let versao: i64 = c.query_row("PRAGMA user_version", [], |l| l.get(0))?;
    if versao < 1 { c.execute_batch(PERFIS)?; }
    if versao < 2 { c.execute_batch(CODIGO)?; }
    if versao < 3 { c.execute_batch(SERVICOS)?; }
    if versao < 4 { c.execute_batch(ASSINADO)?; }
    if versao < 5 { c.execute_batch(LIBERADAS)?; }
    if versao < 6 { c.execute_batch(CADASTRO)?; }
    if versao < 7 { c.execute_batch(EXCLUIDOS)?; }
    if versao < 8 { c.execute_batch(CNPJ)?; }
    // O painel fechou no meio de um pedido: a memória dele se perdeu.
    c.execute("UPDATE acoes SET fim=inicio, resultado='Sem resposta: o painel foi reiniciado.' WHERE fim IS NULL", [])?;
    Ok(c)
}

/// Guarda uma cópia por dia na pasta `copias` e apaga as que passaram de 14.
pub fn copiar(c: &Connection, banco: &str) -> Result<(), String> {
    let falha = |e: &dyn std::fmt::Display| e.to_string();
    let pasta = std::path::Path::new(banco).with_file_name("copias");
    std::fs::create_dir_all(&pasta).map_err(|e| falha(&e))?;
    let hoje: String = c.query_row("SELECT date('now','localtime')", [], |l| l.get(0)).map_err(|e| falha(&e))?;
    let destino = pasta.join(format!("painel-{hoje}.db"));
    if destino.exists() { return Ok(()); }
    // Só ganha o nome final depois de pronta: uma cópia interrompida não conta.
    let parcial = pasta.join("em-andamento.tmp");
    if parcial.exists() { std::fs::remove_file(&parcial).map_err(|e| falha(&e))?; }
    c.execute("VACUUM INTO ?1", [parcial.to_string_lossy()]).map_err(|e| falha(&e))?;
    sem_entradas(&parcial).map_err(|e| falha(&e))?;
    std::fs::rename(&parcial, &destino).map_err(|e| falha(&e))?;
    let mut copias: Vec<_> = std::fs::read_dir(&pasta).map_err(|e| falha(&e))?.flatten().map(|x| x.path())
        .filter(|p| p.file_name().is_some_and(|n| copia_do_dia(&n.to_string_lossy()))).collect();
    // Data maior que a de hoje: o relógio estava errado. Sai primeiro, senão a cópia de hoje seria a apagada.
    copias.sort_by_key(|p| (*p <= destino, p.clone()));
    for antiga in copias.iter().rev().skip(14) { std::fs::remove_file(antiga).map_err(|e| falha(&e))?; }
    Ok(())
}

/// Quem estava dentro no dia da cópia não volta a estar quando ela for usada. O segredo do autenticador também não sai na cópia.
fn sem_entradas(copia: &std::path::Path) -> Result<()> {
    let c = Connection::open(copia)?;
    c.execute_batch("PRAGMA journal_mode=MEMORY; PRAGMA secure_delete=ON; DELETE FROM entradas; DELETE FROM aparelhos; UPDATE usuarios SET codigo=NULL, codigo_ativo=0, codigo_passo=0;")?;
    c.close().map_err(|(_, e)| e)
}

/// `painel-AAAA-MM-DD.db`. Outro arquivo na pasta não é nosso e não é apagado.
fn copia_do_dia(nome: &str) -> bool {
    nome.strip_prefix("painel-").and_then(|n| n.strip_suffix(".db"))
        .is_some_and(|dia| dia.len() == 10 && dia.chars().all(|c| c.is_ascii_digit() || c == '-'))
}

/// Fecha no histórico as conexões que o computador não informa mais.
pub fn conferir_conexoes(c: &Connection, id: &str, abertas: &[i64], agora: i64) -> Result<()> {
    let mut busca = c.prepare_cached("SELECT id, conexao FROM conexoes WHERE computador=?1 AND fim IS NULL AND inicio<?2")?;
    let linhas: Vec<(i64, i64)> = busca.query_map(params![id, agora - 10], |l| Ok((l.get(0)?, l.get(1)?)))?.collect::<Result<_>>()?;
    for (linha, conexao) in linhas {
        if !abertas.contains(&conexao) {
            c.execute("UPDATE conexoes SET fim=?1 WHERE id=?2", params![agora, linha])?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod testes {
    #[test]
    fn cadastro_anterior_ganha_perfis_sem_perder_nada() {
        let caminho = std::env::temp_dir().join(format!("painel-antigo-{}.db", std::process::id()));
        let nome = caminho.to_string_lossy().into_owned();
        let c = rusqlite::Connection::open(&caminho).unwrap();
        c.execute_batch("
            CREATE TABLE usuarios (id INTEGER PRIMARY KEY, nome TEXT NOT NULL, usuario TEXT NOT NULL UNIQUE COLLATE NOCASE,
              senha TEXT NOT NULL, adm INTEGER NOT NULL DEFAULT 0, ativo INTEGER NOT NULL DEFAULT 1, visto INTEGER);
            CREATE TABLE computadores (id TEXT PRIMARY KEY, uuid TEXT NOT NULL DEFAULT '', empresa INTEGER, apelido TEXT NOT NULL DEFAULT '', criado INTEGER NOT NULL);
            INSERT INTO usuarios (nome, usuario, senha, adm) VALUES ('Ana','ana','x',1), ('Beto','beto','x',0);
            INSERT INTO computadores (id, apelido, criado) VALUES ('123456','Caixa',1);").unwrap();
        c.close().unwrap();
        for _ in 0..2 {
            let c = super::abrir(&nome).unwrap();
            let l: Vec<(String, Option<String>)> = c.prepare("SELECT u.usuario, p.nome FROM usuarios u LEFT JOIN perfis p ON p.id=u.perfil ORDER BY u.id").unwrap()
                .query_map([], |l| Ok((l.get(0)?, l.get(1)?))).unwrap().map(Result::unwrap).collect();
            assert_eq!(l, [("ana".into(), None), ("beto".into(), Some("Técnico".into()))]);
            assert_eq!(c.query_row("SELECT count(*) FROM perfis", [], |l| l.get::<_, i64>(0)).unwrap(), 3);
            assert_eq!(c.query_row("SELECT apelido FROM computadores", [], |l| l.get::<_, String>(0)).unwrap(), "Caixa");
        }
        for fim in ["", "-wal", "-shm"] { std::fs::remove_file(format!("{nome}{fim}")).ok(); }
    }
}
