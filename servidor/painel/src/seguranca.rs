//! Senhas, códigos de entrada e limite de tentativas.
use argon2::{password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString}, Argon2};
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use sha2::{Digest, Sha256};
use std::{collections::HashMap, sync::Mutex};

fn sorteio<const N: usize>() -> [u8; N] {
    let mut b = [0u8; N];
    getrandom::fill(&mut b).expect("sorteio do sistema");
    b
}

pub fn novo_token() -> String { URL_SAFE_NO_PAD.encode(sorteio::<32>()) }
/// Só o resumo do código fica no banco: quem copiar o banco não consegue entrar com ele.
pub fn resumo(token: &str) -> String { URL_SAFE_NO_PAD.encode(Sha256::digest(token)) }

pub fn embaralhar(senha: &str) -> Option<String> {
    let sal = SaltString::encode_b64(&sorteio::<16>()).ok()?;
    Some(Argon2::default().hash_password(senha.as_bytes(), &sal).ok()?.to_string())
}

pub fn confere(senha: &str, guardada: &str) -> bool {
    PasswordHash::new(guardada).is_ok_and(|h| Argon2::default().verify_password(senha.as_bytes(), &h).is_ok())
}

/// Bloqueia por 15 minutos depois de 5 erros seguidos, por nome de usuário e por endereço.
#[derive(Default)]
pub struct Tentativas(Mutex<HashMap<String, (u32, i64)>>);
const PRAZO: i64 = 15 * 60;

impl Tentativas {
    pub fn bloqueado(&self, chaves: &[String], agora: i64) -> bool {
        let m = self.0.lock().unwrap();
        chaves.iter().any(|c| m.get(c).is_some_and(|(n, ate)| *n >= 5 && *ate > agora))
    }
    pub fn errou(&self, chaves: &[String], agora: i64) {
        let mut m = self.0.lock().unwrap();
        m.retain(|_, (_, ate)| *ate > agora);
        for c in chaves {
            let e = m.entry(c.clone()).or_insert((0, 0));
            *e = (e.0 + 1, agora + PRAZO);
        }
    }
    pub fn acertou(&self, chaves: &[String]) {
        let mut m = self.0.lock().unwrap();
        for c in chaves { m.remove(c); }
    }
}
