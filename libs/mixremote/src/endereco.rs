//! Endereços do portal. Fora de `localhost`, somente `https://` e `wss://`.
use anyhow::{bail, Context, Result};
use url::Url;

#[derive(Clone, Debug)]
pub struct Portal(Url);

impl Portal {
    pub fn novo(endereco: &str) -> Result<Self> {
        let u = Url::parse(endereco.trim()).context("endereço do portal inválido")?;
        let host = u.host_str().context("endereço do portal sem host")?;
        let local = matches!(host, "localhost" | "127.0.0.1" | "[::1]");
        match u.scheme() {
            "https" => {}
            "http" if local => {}
            _ => bail!("o portal precisa usar https://"),
        }
        if !u.username().is_empty() || u.password().is_some() || u.query().is_some() || u.fragment().is_some() || u.path() != "/" {
            bail!("o endereço do portal deve ter só o host e a porta");
        }
        Ok(Self(u))
    }

    /// Valor do cabeçalho `Origin`, exigido pelo portal em pedidos que não são GET.
    pub fn origem(&self) -> String {
        self.0.origin().ascii_serialization()
    }

    pub fn http(&self, caminho: &str) -> String {
        self.origem() + caminho
    }

    pub fn ws(&self, caminho: &str) -> String {
        // https vira wss, http vira ws.
        self.http(caminho).replacen("http", "ws", 1)
    }

    pub fn host_e_porta(&self) -> (String, u16) {
        let host = self.0.host_str().unwrap_or_default().trim_matches(|c| c == '[' || c == ']').to_owned();
        (host, self.0.port_or_known_default().unwrap_or(443))
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn so_aceita_criptografia_fora_do_localhost() {
        for bom in ["https://portal.exemplo.invalid", "https://portal.exemplo.invalid:8443/", "http://localhost:8080", "http://127.0.0.1:9", "http://[::1]:9"] {
            assert!(Portal::novo(bom).is_ok(), "{bom}");
        }
        for ruim in [
            "http://portal.exemplo.invalid", "ws://portal.exemplo.invalid", "http://192.0.2.10:8080", "http://localhost.exemplo.invalid",
            "http://localhost@portal.exemplo.invalid", "https://a:b@portal.exemplo.invalid", "https://portal.exemplo.invalid/x", "https://portal.exemplo.invalid/?a=1", "",
        ] {
            assert!(Portal::novo(ruim).is_err(), "{ruim}");
        }
    }

    #[test]
    fn monta_enderecos() {
        let p = Portal::novo("https://portal.exemplo.invalid:8443").unwrap();
        assert_eq!(p.ws("/ws/agente"), "wss://portal.exemplo.invalid:8443/ws/agente");
        assert_eq!(p.http("/api/app/bilhete"), "https://portal.exemplo.invalid:8443/api/app/bilhete");
        assert_eq!(Portal::novo("http://localhost:8080").unwrap().ws("/ws/agente"), "ws://localhost:8080/ws/agente");
        assert_eq!(Portal::novo("https://p.exemplo.invalid").unwrap().host_e_porta().1, 443);
    }
}
