//! Programa do técnico: troca o bilhete do link pelo número e pela senha de uso único.
use crate::{endereco::Portal, senha::{sortear, Senha}};
use anyhow::{bail, Context, Result};
use serde_json::{json, Value};
use std::{collections::HashMap, sync::Mutex, time::{Duration, Instant}};
use url::Url;
use zeroize::Zeroizing;

const TAMANHO_MAXIMO: usize = 16 * 1024;

#[derive(Debug)]
pub struct Acesso {
    pub rustdesk_id: String,
    pub senha: Senha,
    pub computador: String,
    pub empresa: String,
}

/// Aceita somente `mixremote://conectar?bilhete=...`.
pub fn extrair(link: &str) -> Result<Zeroizing<String>> {
    const INVALIDO: &str = "Link inválido. Abra o acesso pelo portal";
    let u = Url::parse(link.trim()).ok().context(INVALIDO)?;
    if u.scheme() != "mixremote" || u.host_str() != Some("conectar") || !matches!(u.path(), "" | "/") {
        bail!(INVALIDO);
    }
    let mut pares = u.query_pairs();
    match (pares.next(), pares.next()) {
        (Some((nome, valor)), None) if nome == "bilhete" => {
            let b = Zeroizing::new(valor.into_owned());
            let simples = b.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
            if !simples || !(16..=256).contains(&b.len()) {
                bail!(INVALIDO);
            }
            Ok(b)
        }
        _ => bail!(INVALIDO),
    }
}

/// O RustDesk entende `numero@servidor`, `ip:porta` e outros formatos que desviariam a conexão.
fn numero_simples(id: &str) -> bool {
    (6..=32).contains(&id.len()) && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

pub async fn trocar(portal: &Portal, bilhete: &str) -> Result<Acesso> {
    const SEM_REDE: &str = "Não foi possível falar com o portal. Verifique a internet e tente de novo";
    let http = reqwest::Client::builder()
        .use_preconfigured_tls(crate::tls::configuracao()?)
        .redirect(reqwest::redirect::Policy::none())
        .timeout(Duration::from_secs(15))
        .build()?;
    let corpo = Zeroizing::new(json!({ "bilhete": bilhete }).to_string());
    let mut resposta = http
        .post(portal.http("/api/app/bilhete"))
        .header("content-type", "application/json")
        .header("origin", portal.origem())
        .body(corpo.as_bytes().to_vec())
        .send()
        .await
        .context(SEM_REDE)?;
    let ok = resposta.status().is_success();
    let mut dados = Zeroizing::new(Vec::with_capacity(1024));
    while let Some(parte) = resposta.chunk().await.context(SEM_REDE)? {
        if dados.len() + parte.len() > TAMANHO_MAXIMO {
            bail!("Resposta inesperada do portal");
        }
        dados.extend_from_slice(&parte);
    }
    let mut v: Value = serde_json::from_slice(&dados).map_err(|_| anyhow::anyhow!("Resposta inesperada do portal"))?;
    if !ok {
        let erro: String = v["erro"].as_str().unwrap_or("O portal recusou o acesso").chars().take(300).collect();
        bail!("{erro}");
    }
    let senha = match v["senha"].take() {
        Value::String(s) if !s.is_empty() => Senha::de(s),
        _ => bail!("Resposta inesperada do portal"),
    };
    let campo = |n: &str| v[n].as_str().unwrap_or_default().chars().filter(|c| !c.is_control()).take(120).collect::<String>();
    let rustdesk_id = campo("rustdeskId");
    if !numero_simples(&rustdesk_id) {
        bail!("Resposta inesperada do portal");
    }
    Ok(Acesso { rustdesk_id, senha, computador: campo("computador"), empresa: campo("empresa") })
}

/// Guarda a senha entre a troca e a abertura da sessão. A interface só vê uma referência,
/// que serve uma vez e vence em 60 segundos.
#[derive(Default)]
pub struct Cofre(Mutex<HashMap<String, (Senha, Instant)>>);

const PREFIXO: &str = "mixremote-ref:";

impl Cofre {
    pub fn guardar(&self, senha: Senha) -> Result<String> {
        let referencia = format!("{PREFIXO}{}", &*sortear(24)?);
        let mut m = self.0.lock().unwrap();
        m.retain(|_, (_, quando)| quando.elapsed() < crate::senha::VALIDADE);
        m.insert(referencia.clone(), (senha, Instant::now()));
        Ok(referencia)
    }

    pub fn retirar(&self, referencia: &str) -> Option<Senha> {
        let (senha, quando) = self.0.lock().unwrap().remove(referencia)?;
        (quando.elapsed() < crate::senha::VALIDADE).then_some(senha)
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn so_aceita_o_link_do_portal() {
        let b = "a".repeat(32);
        for bom in [format!("mixremote://conectar?bilhete={b}"), format!("mixremote://conectar/?bilhete={b}")] {
            assert_eq!(*extrair(&bom).unwrap(), b);
        }
        for ruim in [
            format!("mixremote://conectar?bilhete={b}&senha=x"),
            format!("mixremote://conectar/123?bilhete={b}"),
            format!("mixremote://connection/new/123?password={b}"),
            format!("rustdesk://conectar?bilhete={b}"),
            format!("mixremote://conectar?bilhete={b}%26x"),
            "mixremote://conectar?bilhete=curto".into(),
            "mixremote://123456789".into(),
            "".into(),
        ] {
            let e = extrair(&ruim).unwrap_err().to_string();
            assert!(!e.contains(&b), "o erro não pode citar o bilhete");
        }
    }

    #[test]
    fn numero_nao_desvia_a_conexao() {
        assert!(numero_simples("123456789"));
        for ruim in ["123456789@outro.exemplo.invalid", "192.0.2.1:21118", "192.0.2.1", "123456789/r", "1", "123456789?key=x"] {
            assert!(!numero_simples(ruim), "{ruim}");
        }
    }

    #[test]
    fn referencia_serve_uma_vez() {
        let c = Cofre::default();
        let r = c.guardar(Senha::de("segredo".into())).unwrap();
        assert!(!r.contains("segredo"));
        assert!(c.retirar("mixremote-ref:outra").is_none());
        assert_eq!(c.retirar(&r).unwrap().expor(), "segredo");
        assert!(c.retirar(&r).is_none());
    }
}
