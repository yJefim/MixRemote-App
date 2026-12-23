//! Autorização de cada conexão: a senha fixa, sozinha, não abre mais nenhum computador.
//!
//! O Técnico pede um bilhete para um computador e o entrega na conexão. O Cliente pergunta ao painel, em conversa
//! assinada, se o bilhete vale. Vale uma vez, só para aquele computador e por um minuto. Fica só na memória.
use crate::seguranca;
use std::{collections::HashMap, sync::Mutex};

const PRAZO: i64 = 60;
/// Um técnico não chega perto disto. Impede que um programa com defeito encha a memória.
const MAX_POR_PESSOA: usize = 200;

struct Bilhete { computador: String, usuario: i64, criado: i64 }

#[derive(Default)]
pub struct Bilhetes(Mutex<HashMap<String, Bilhete>>);

impl Bilhetes {
    pub fn novo(&self, computador: &str, usuario: i64, t: i64) -> Option<String> {
        let mut m = self.0.lock().unwrap();
        m.retain(|_, b| (0..=PRAZO).contains(&(t - b.criado)));
        if m.values().filter(|b| b.usuario == usuario).count() >= MAX_POR_PESSOA { return None; }
        let bilhete = seguranca::novo_token();
        m.insert(seguranca::resumo(&bilhete), Bilhete { computador: computador.to_owned(), usuario, criado: t });
        Some(bilhete)
    }
    /// De quem é o bilhete. Sai da lista mesmo quando não serve: um computador invadido não o repassa a outro.
    pub fn usar(&self, bilhete: &str, computador: &str, t: i64) -> Option<i64> {
        let b = self.0.lock().unwrap().remove(&seguranca::resumo(bilhete))?;
        (b.computador == computador && (0..=PRAZO).contains(&(t - b.criado))).then_some(b.usuario)
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    #[test]
    fn vale_uma_vez_para_um_computador_e_por_um_minuto() {
        let b = Bilhetes::default();
        let x = b.novo("111111", 7, 1000).unwrap();
        assert_eq!(b.usar(&x, "111111", 1060), Some(7));
        assert_eq!(b.usar(&x, "111111", 1060), None, "uma vez só");
        let x = b.novo("111111", 7, 1000).unwrap();
        assert_eq!(b.usar(&x, "222222", 1001), None, "outro computador");
        assert_eq!(b.usar(&x, "111111", 1001), None, "e não volta a valer");
        let x = b.novo("111111", 7, 1000).unwrap();
        assert_eq!(b.usar(&x, "111111", 1061), None, "venceu");
        assert_eq!(b.usar("", "111111", 1000), None);
    }
}
