//! Identidade Ed25519 deste computador. A chave privada nunca sai daqui.
//! No Windows, quem grava é o serviço, em uma pasta que só o sistema e os administradores leem.
use anyhow::{Context, Result};
use base64::{engine::general_purpose::STANDARD, Engine};
use ring::signature::{Ed25519KeyPair, KeyPair};
use serde_json::{json, Value};
use std::path::Path;
use zeroize::Zeroizing;

pub struct Identidade {
    pkcs8: Zeroizing<Vec<u8>>,
    par: Ed25519KeyPair,
    /// Falso enquanto o portal não respondeu ao cadastro.
    pub confirmada: bool,
}

impl Identidade {
    pub fn nova() -> Result<Self> {
        let doc = Ed25519KeyPair::generate_pkcs8(&ring::rand::SystemRandom::new())
            .map_err(|_| anyhow::anyhow!("não foi possível criar a chave"))?;
        Self::montar(doc.as_ref().to_vec(), false)
    }

    fn montar(pkcs8: Vec<u8>, confirmada: bool) -> Result<Self> {
        let pkcs8 = Zeroizing::new(pkcs8);
        let par = Ed25519KeyPair::from_pkcs8(&pkcs8).map_err(|_| anyhow::anyhow!("chave inválida"))?;
        Ok(Self { pkcs8, par, confirmada })
    }

    /// `None` quando este computador ainda não foi autorizado.
    pub fn ler(caminho: &Path) -> Result<Option<Self>> {
        let texto = match std::fs::read_to_string(caminho) {
            Ok(t) => Zeroizing::new(t),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(e).context("não foi possível ler a identidade"),
        };
        // O erro do serde pode citar o conteúdo: fica de fora.
        let v: Value = serde_json::from_str(&texto).map_err(|_| anyhow::anyhow!("identidade inválida"))?;
        let chave = STANDARD
            .decode(v["chave"].as_str().context("identidade inválida")?)
            .map_err(|_| anyhow::anyhow!("identidade inválida"))?;
        Ok(Some(Self::montar(chave, v["confirmada"].as_bool().unwrap_or(false))?))
    }

    /// Grava ao lado e troca de lugar, para uma queda de energia não deixar o arquivo pela metade.
    pub fn gravar(&self, caminho: &Path) -> Result<()> {
        std::fs::create_dir_all(caminho.parent().context("caminho inválido")?)?;
        let texto = Zeroizing::new(
            json!({ "chave": STANDARD.encode(&*self.pkcs8), "confirmada": self.confirmada }).to_string(),
        );
        let novo = caminho.with_extension("novo");
        let mut opcoes = std::fs::OpenOptions::new();
        opcoes.write(true).create(true).truncate(true);
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut opcoes, 0o600);
        let mut arquivo = opcoes.open(&novo)?;
        std::io::Write::write_all(&mut arquivo, texto.as_bytes())?;
        arquivo.sync_all()?;
        drop(arquivo);
        Ok(std::fs::rename(novo, caminho)?)
    }

    pub fn apagar(caminho: &Path) -> Result<()> {
        match std::fs::remove_file(caminho) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e.into()),
            _ => Ok(()),
        }
    }

    pub fn chave_publica(&self) -> String {
        STANDARD.encode(self.par.public_key().as_ref())
    }

    pub fn assinar(&self, nonce: &str) -> String {
        STANDARD.encode(self.par.sign(format!("mixremote-agente:{nonce}").as_bytes()).as_ref())
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use ring::signature::{UnparsedPublicKey, ED25519};

    #[test]
    fn grava_le_assina_e_apaga() {
        let caminho = std::env::temp_dir().join(format!("mix-id-{}", std::process::id())).join("identidade.json");
        assert!(Identidade::ler(&caminho).unwrap().is_none());
        let mut a = Identidade::nova().unwrap();
        a.gravar(&caminho).unwrap();
        a.confirmada = true;
        a.gravar(&caminho).unwrap();
        let b = Identidade::ler(&caminho).unwrap().unwrap();
        assert!(b.confirmada);
        assert_eq!(a.chave_publica(), b.chave_publica());

        let publica = STANDARD.decode(b.chave_publica()).unwrap();
        assert_eq!(publica.len(), 32);
        let assinatura = STANDARD.decode(b.assinar("abc")).unwrap();
        let publica = UnparsedPublicKey::new(&ED25519, publica);
        assert!(publica.verify(b"mixremote-agente:abc", &assinatura).is_ok());
        assert!(publica.verify(b"abc", &assinatura).is_err());

        std::fs::write(&caminho, "{\"chave\":\"segredo\"}").unwrap();
        assert!(!format!("{:#}", Identidade::ler(&caminho).err().unwrap()).contains("segredo"));
        Identidade::apagar(&caminho).unwrap();
        Identidade::apagar(&caminho).unwrap();
        assert!(Identidade::ler(&caminho).unwrap().is_none());
        std::fs::remove_dir_all(caminho.parent().unwrap()).unwrap();
    }
}
