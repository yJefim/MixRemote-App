//! Pedidos do MixRemote Técnico, cifrados com a chave que o servidor já tem (`id_ed25519`, criada pelo hbbs).
//! A outra ponta está em `src/cofre.rs` do programa.
use base64::{engine::general_purpose::STANDARD, Engine};
use crypto_box::{aead::Aead, PublicKey, SalsaBox, SecretKey};
use serde_json::Value;
use sha2::{Digest, Sha256, Sha512};
use std::path::{Path, PathBuf};

/// Só o caminho: a chave é lida a cada pedido, porque o hbbs pode criá-la depois.
pub struct Cofre(PathBuf);

/// `unico` identifica o pedido para não valer duas vezes. Sai do texto cifrado e não da chave do programa: a mesma
/// conta X25519 aceita a chave escrita de outros jeitos, e o pedido repetido pareceria novo.
pub struct Aberto { pub pedido: Value, pub unico: [u8; 32], programa: [u8; 32], caixa: SalsaBox }

impl Cofre {
    pub fn novo(banco: &str) -> Self { Cofre(Path::new(banco).with_file_name("id_ed25519")) }

    fn chave(&self) -> Option<SecretKey> {
        let b = STANDARD.decode(std::fs::read_to_string(&self.0).ok()?.trim()).ok().filter(|b| b.len() == 64)?;
        // A mesma conversão de Ed25519 para X25519 da libsodium.
        let mut s: [u8; 32] = Sha512::digest(&b[..32])[..32].try_into().ok()?;
        s[0] &= 248;
        s[31] = s[31] & 127 | 64;
        Some(SecretKey::from(s))
    }

    /// Chave pública do programa (32), número único (24) e texto cifrado, em base64.
    pub fn abrir(&self, corpo: &[u8]) -> Option<Aberto> {
        let b = STANDARD.decode(corpo.trim_ascii()).ok().filter(|b| b.len() > 56)?;
        let programa: [u8; 32] = b[..32].try_into().ok()?;
        let caixa = SalsaBox::new(&PublicKey::from(programa), &self.chave()?);
        let texto = caixa.decrypt(b[32..56].into(), &b[56..]).ok()?;
        Some(Aberto { pedido: serde_json::from_slice(&texto).ok()?, unico: Sha256::digest(&b[32..]).into(), programa, caixa })
    }
}

impl Aberto {
    /// Chave pública do computador que assinou este pedido. `None`: sem assinatura ou assinatura errada.
    pub fn assinante(&self) -> Option<String> {
        use ed25519_dalek::{Signature, VerifyingKey};
        let pk = self.pedido["pk"].as_str()?;
        let chave = VerifyingKey::from_bytes(&STANDARD.decode(pk).ok()?.try_into().ok()?).ok()?;
        let ass = Signature::from_slice(&STANDARD.decode(self.pedido["ass"].as_str()?).ok()?).ok()?;
        chave.verify_strict(&[b"MixRemote".as_slice(), &self.programa].concat(), &ass).ok()?;
        Some(STANDARD.encode(chave.as_bytes()))
    }
    pub fn responder(&self, situacao: u16, v: &Value) -> Option<String> {
        let mut b = vec![0u8; 24];
        getrandom::fill(&mut b).ok()?;
        let texto = serde_json::json!({ "s": situacao, "v": v }).to_string();
        let cifrado = self.caixa.encrypt(b[..24].into(), texto.as_bytes()).ok()?;
        b.extend(cifrado);
        Some(STANDARD.encode(b))
    }
}
