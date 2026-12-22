//! Mensagens do `/ws/agente`. Contrato: `docs/08-rustdesk.md` e `docs/05-api.md` do portal.
use crate::{identidade::Identidade, senha::{Senha, VALIDADE}};
use anyhow::{bail, Context, Result};
use serde_json::{json, Value};
use zeroize::Zeroizing;

#[derive(Debug, PartialEq)]
pub enum DoPortal {
    Desafio(String),
    Pronto { empresa: String },
    Erro { codigo: String, erro: String },
    Liberar { pedido: String, tecnico: String },
    Encerrar { pedido: String },
    Revogado,
    /// Mensagens de versões mais novas do portal são ignoradas.
    Desconhecida,
}

fn texto(v: &Value, campo: &str, maximo: usize) -> Result<String> {
    let t = v[campo].as_str().with_context(|| format!("mensagem do portal sem {campo}"))?;
    if t.len() > maximo {
        bail!("mensagem do portal com {campo} grande demais");
    }
    // Nomes vão para a tela: sem quebra de linha nem caractere de controle.
    Ok(t.chars().filter(|c| !c.is_control()).collect())
}

pub fn ler(mensagem: &str) -> Result<DoPortal> {
    let v: Value = serde_json::from_str(mensagem).map_err(|_| anyhow::anyhow!("mensagem inválida do portal"))?;
    Ok(match v["tipo"].as_str().unwrap_or_default() {
        "desafio" => DoPortal::Desafio(texto(&v, "nonce", 200)?),
        "pronto" => DoPortal::Pronto { empresa: texto(&v, "empresa", 400).unwrap_or_default() },
        "erro" => DoPortal::Erro {
            codigo: texto(&v, "codigo", 60).unwrap_or_default(),
            erro: texto(&v, "erro", 400).unwrap_or_else(|_| "Pedido recusado pelo portal".into()),
        },
        "liberar" => DoPortal::Liberar { pedido: texto(&v, "pedido", 100)?, tecnico: texto(&v, "tecnico", 200)? },
        "encerrar" => DoPortal::Encerrar { pedido: texto(&v, "pedido", 100)? },
        "revogado" => DoPortal::Revogado,
        _ => DoPortal::Desconhecida,
    })
}

/// Dados do computador, iguais em `registrar` e `entrar`.
pub struct Computador<'a> {
    pub sistema: &'a str,
    pub ip_local: &'a str,
    pub rustdesk_id: &'a str,
}

pub struct Cadastro<'a> {
    pub codigo: &'a str,
    pub nome: &'a str,
    pub usuario: &'a str,
}

pub fn identificar(id: &Identidade, nonce: &str, c: &Computador, cadastro: Option<Cadastro>) -> String {
    let mut m = json!({
        "tipo": "entrar",
        "chave": id.chave_publica(),
        "assinatura": id.assinar(nonce),
        "sistema": c.sistema,
        "ipLocal": c.ip_local,
        "rustdeskId": c.rustdesk_id,
    });
    if let Some(r) = cadastro {
        m["tipo"] = json!("registrar");
        m["codigo"] = json!(r.codigo);
        m["nome"] = json!(r.nome);
        m["usuario"] = json!(r.usuario);
        m["termo"] = json!(crate::termo::VERSAO);
    }
    m.to_string()
}

/// `validade` em segundos: os relógios do computador e do portal podem divergir.
pub fn liberado(pedido: &str, senha: &Senha) -> Zeroizing<String> {
    // Montado à mão para não deixar cópias da senha em um `Value`. Ela só tem letras e números.
    let pedido = json!(pedido).to_string();
    let (senha, validade) = (senha.expor(), VALIDADE.as_secs());
    let mut m = Zeroizing::new(String::with_capacity(100 + pedido.len() + senha.len()));
    for parte in ["{\"tipo\":\"liberado\",\"pedido\":", &pedido, ",\"senha\":\"", senha, "\",\"validade\":", &validade.to_string(), "}"] {
        m.push_str(parte);
    }
    m
}

pub fn negado(pedido: &str, motivo: &str) -> String {
    json!({ "tipo": "negado", "pedido": pedido, "motivo": motivo }).to_string()
}

pub fn sessao(pedido: &str, inicio: bool) -> String {
    json!({ "tipo": "sessao", "pedido": pedido, "estado": if inicio { "inicio" } else { "fim" } }).to_string()
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn le_mensagens() {
        assert_eq!(ler(r#"{"tipo":"desafio","nonce":"n"}"#).unwrap(), DoPortal::Desafio("n".into()));
        assert_eq!(
            ler(r#"{"tipo":"liberar","pedido":"p","tecnico":"Técnico\nUm"}"#).unwrap(),
            DoPortal::Liberar { pedido: "p".into(), tecnico: "TécnicoUm".into() }
        );
        assert_eq!(ler(r#"{"tipo":"revogado"}"#).unwrap(), DoPortal::Revogado);
        assert_eq!(ler(r#"{"tipo":"novidade"}"#).unwrap(), DoPortal::Desconhecida);
        assert!(ler(r#"{"tipo":"liberar","tecnico":"x"}"#).is_err());
        assert!(ler(&format!(r#"{{"tipo":"desafio","nonce":"{}"}}"#, "a".repeat(201))).is_err());
        assert!(ler("oi").is_err());
    }

    #[test]
    fn monta_mensagens() {
        let id = Identidade::nova().unwrap();
        let c = Computador { sistema: "Windows 11", ip_local: "192.0.2.5", rustdesk_id: "123456789" };
        let v: Value = serde_json::from_str(&identificar(&id, "n", &c, None)).unwrap();
        assert_eq!((v["tipo"].as_str(), v["rustdeskId"].as_str()), (Some("entrar"), Some("123456789")));
        assert!(v.get("codigo").is_none());
        let r = Cadastro { codigo: "ABC", nome: "PC", usuario: "u" };
        let v: Value = serde_json::from_str(&identificar(&id, "n", &c, Some(r))).unwrap();
        assert_eq!((v["tipo"].as_str(), v["termo"].as_str()), (Some("registrar"), Some(crate::termo::VERSAO)));

        let s = Senha::sortear().unwrap();
        let v: Value = serde_json::from_str(&liberado("p\"1", &s)).unwrap();
        assert_eq!(v["pedido"], "p\"1");
        assert_eq!(v["senha"], s.expor());
        assert_eq!(v["validade"], 60);
    }
}
