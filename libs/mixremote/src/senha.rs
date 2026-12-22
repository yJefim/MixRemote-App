//! Senha de uso único. Nunca vai para log, arquivo ou linha de comando.
use ring::rand::{SecureRandom, SystemRandom};
use std::time::Duration;
use zeroize::Zeroizing;

/// Tempo para iniciar a conexão depois que o acesso é liberado.
pub const VALIDADE: Duration = Duration::from_secs(60);
const TAMANHO: usize = 20;
// 32 símbolos: cada byte sorteado vira um símbolo sem preferência por nenhum (5 bits cada, 100 no total).
const SIMBOLOS: &[u8; 32] = b"abcdefghijkmnpqrstuvwxyz23456789";

/// Texto apagado da memória ao ser descartado e que não aparece em `{:?}`.
#[derive(Clone)]
pub struct Senha(Zeroizing<String>);

impl Senha {
    pub fn sortear() -> anyhow::Result<Self> {
        Ok(Self(sortear(TAMANHO)?))
    }

    pub fn de(texto: String) -> Self {
        Self(Zeroizing::new(texto))
    }

    pub fn expor(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Debug for Senha {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str("Senha(***)")
    }
}

pub(crate) fn sortear(tamanho: usize) -> anyhow::Result<Zeroizing<String>> {
    let mut bytes = Zeroizing::new(vec![0u8; tamanho]);
    SystemRandom::new().fill(&mut bytes).map_err(|_| anyhow::anyhow!("o gerador de números aleatórios falhou"))?;
    let mut texto = Zeroizing::new(String::with_capacity(tamanho));
    texto.extend(bytes.iter().map(|b| SIMBOLOS[(b & 31) as usize] as char));
    Ok(texto)
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn sorteia_sem_repetir_e_nao_se_mostra() {
        let unicos: std::collections::HashSet<char> = SIMBOLOS.iter().map(|b| *b as char).collect();
        assert_eq!(unicos.len(), 32);
        let (a, b) = (Senha::sortear().unwrap(), Senha::sortear().unwrap());
        assert_eq!(a.expor().len(), TAMANHO);
        assert_ne!(a.expor(), b.expor());
        assert!(!format!("{a:?}").contains(a.expor()));
    }
}
