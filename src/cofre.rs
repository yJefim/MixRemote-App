//! Pedidos do MixRemote Técnico ao painel, cifrados com a chave pública do servidor que o programa já tem.
//! O painel atende por HTTP: sem isto, quem escutasse a rede leria a senha do técnico, e quem se passasse
//! pelo painel poderia trocar a lista de computadores.
//!
//! Cada pedido usa um par de chaves novo. Só quem tem a chave privada do servidor lê o pedido e consegue responder.
use hbb_common::sodiumoxide::crypto::{box_, sign};
use serde_json::Value;

pub struct Pedido {
    chave: box_::PrecomputedKey,
    pub corpo: Vec<u8>,
}

/// `servidor` é a chave Ed25519 do hbbs. O pedido leva a nossa chave pública, o número único e o texto cifrado.
/// `assinar`: chave privada do computador. O Cliente assina cada pedido, para outro aparelho não falar em nome dele.
pub fn fechar(servidor: &[u8], conteudo: &Value, assinar: Option<&[u8]>) -> Option<Pedido> {
    let servidor = sign::to_curve25519_pk(&sign::PublicKey::from_slice(servidor)?).ok()?;
    let (publica, secreta) = box_::gen_keypair();
    let chave = box_::precompute(&servidor, &secreta);
    let mut conteudo = conteudo.clone();
    if let Some(sk) = assinar {
        // Assina a chave deste pedido: a assinatura não serve em nenhum outro.
        let texto = [b"MixRemote".as_slice(), &publica.0].concat();
        let assinatura = sign::sign_detached(&texto, &sign::SecretKey::from_slice(sk)?);
        conteudo["ass"] = crate::encode64(assinatura.to_bytes()).into();
    }
    let numero = box_::gen_nonce();
    let mut corpo = publica.0.to_vec();
    corpo.extend(numero.0);
    corpo.extend(box_::seal_precomputed(conteudo.to_string().as_bytes(), &numero, &chave));
    Some(Pedido { chave, corpo })
}

impl Pedido {
    /// Devolve `{"s": situação, "v": resposta}`. Vazio se não veio do nosso servidor.
    pub fn abrir(&self, resposta: &[u8]) -> Option<Value> {
        let numero = box_::Nonce::from_slice(resposta.get(..box_::NONCEBYTES)?)?;
        let texto = box_::open_precomputed(&resposta[box_::NONCEBYTES..], &numero, &self.chave).ok()?;
        let v: Value = serde_json::from_slice(&texto).ok()?;
        // Sem `s`, seria o nosso próprio pedido devolvido.
        v["s"].is_u64().then_some(v)
    }
}
