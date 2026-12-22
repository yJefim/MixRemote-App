//! Código de 6 números dos aplicativos autenticadores (TOTP, RFC 6238: SHA-1, 30 segundos).
use hmac::{Hmac, Mac};
use sha1::Sha1;

const LETRAS: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";

pub fn novo_segredo() -> Option<String> {
    let mut b = [0u8; 20];
    getrandom::fill(&mut b).ok()?;
    // 160 bits: exatamente 32 letras em base32, sem sobra.
    Some(b.chunks(5).flat_map(|p| {
        let n = p.iter().fold(0u64, |n, x| n << 8 | *x as u64);
        (0..8).map(move |i| LETRAS[(n >> (35 - 5 * i) & 31) as usize] as char)
    }).collect())
}

fn abrir(segredo: &str) -> Option<Vec<u8>> {
    let (mut n, mut bits, mut b) = (0u32, 0, Vec::new());
    for c in segredo.bytes() {
        n = n << 5 | LETRAS.iter().position(|x| *x == c)? as u32;
        bits += 5;
        if bits >= 8 { bits -= 8; b.push((n >> bits) as u8); n &= (1 << bits) - 1; }
    }
    Some(b)
}

fn codigo(segredo: &[u8], passo: i64) -> Option<u32> {
    let mut h = Hmac::<Sha1>::new_from_slice(segredo).ok()?;
    h.update(&passo.to_be_bytes());
    let r = h.finalize().into_bytes();
    let i = (r[19] & 15) as usize;
    Some((u32::from_be_bytes([r[i], r[i + 1], r[i + 2], r[i + 3]]) & 0x7fff_ffff) % 1_000_000)
}

/// Devolve o passo de 30 segundos do código certo. Aceita um passo de diferença de relógio e nunca o mesmo código duas vezes.
pub fn conferir(segredo: &str, digitado: &str, agora: i64, ultimo: i64) -> Option<i64> {
    let d: String = digitado.chars().filter(|c| !c.is_whitespace()).collect();
    if d.len() != 6 || !d.bytes().all(|c| c.is_ascii_digit()) { return None; }
    let (d, s, passo) = (d.parse::<u32>().ok()?, abrir(segredo)?, agora / 30);
    (passo - 1..=passo + 1).find(|p| *p > ultimo && codigo(&s, *p) == Some(d))
}

pub fn endereco(usuario: &str, segredo: &str) -> String {
    let nome: String = usuario.bytes().map(|b| if b.is_ascii_alphanumeric() { (b as char).to_string() } else { format!("%{b:02X}") }).collect();
    format!("otpauth://totp/MixRemote:{nome}?secret={segredo}&issuer=MixRemote")
}

/// Desenho do QR para a página: lado e caminho SVG.
pub fn qr(texto: &str) -> Option<(i32, String)> {
    let q = qrcodegen::QrCode::encode_text(texto, qrcodegen::QrCodeEcc::Medium).ok()?;
    let mut d = String::new();
    for y in 0..q.size() {
        for x in 0..q.size() {
            if q.get_module(x, y) { d += &format!("M{},{}h1v1h-1z", x + 4, y + 4); }
        }
    }
    Some((q.size() + 8, d))
}

#[cfg(test)]
mod testes {
    use super::*;
    #[test]
    fn segue_a_norma() {
        // Exemplos da RFC 6238, com os 6 últimos números.
        let s = "GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ";
        for (t, c) in [(59, "287082"), (1111111109, "081804"), (1234567890, "005924"), (20000000000, "353130")] {
            assert_eq!(conferir(s, c, t, 0), Some(t / 30));
            assert_eq!(conferir(s, c, t, t / 30), None, "o mesmo código não vale duas vezes");
            assert_eq!(conferir(s, c, t + 90, 0), None);
        }
        assert_eq!(conferir(s, "287 082", 59, 0), Some(1));
        assert_eq!(conferir(s, "", 59, 0), None);
        let novo = novo_segredo().unwrap();
        assert_eq!((novo.len(), abrir(&novo).unwrap().len()), (32, 20));
    }
}
