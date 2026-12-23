//! Dados da empresa. O CNPJ é guardado sem pontos e mostrado com eles.
use crate::{erro, repetido, texto, Erro};
use rusqlite::{params, Connection};
use serde_json::Value;

/// `cnpj` e `servidor` vazios (`None`): o programa é anterior à beta 0.13.0 e não os conhece. O que está gravado fica.
pub struct Empresa { nome: String, observacao: String, cnpj: Option<String>, servidor: Option<String> }

pub fn ler(v: &Value) -> Result<Empresa, Erro> {
    let nome = texto(v, "nome", 80);
    if nome.is_empty() { return erro("Escreva o nome da empresa."); }
    let cnpj = v["cnpj"].as_str().map(|_| texto(v, "cnpj", 40).chars().filter(|c| c.is_alphanumeric()).collect::<String>().to_uppercase());
    if cnpj.as_deref().is_some_and(|x| !x.is_empty() && !valido(x)) { return erro("CNPJ inválido. Confira os números ou deixe em branco."); }
    Ok(Empresa { nome, observacao: texto(v, "observacao", 400), cnpj, servidor: v["servidor"].as_str().map(|_| texto(v, "servidor", 80)) })
}
impl Empresa {
    pub fn gravar(&self, c: &Connection, id: Option<i64>) -> rusqlite::Result<usize> {
        match id {
            Some(id) => c.execute("UPDATE empresas SET nome=?1, observacao=?2, cnpj=coalesce(?3,cnpj), servidor=coalesce(?4,servidor) WHERE id=?5",
                params![self.nome, self.observacao, self.cnpj, self.servidor, id]),
            None => c.execute("INSERT INTO empresas (nome, observacao, cnpj, servidor) VALUES (?1,?2,coalesce(?3,''),coalesce(?4,''))",
                params![self.nome, self.observacao, self.cnpj, self.servidor]),
        }
    }
    pub fn repetida(&self, e: rusqlite::Error, mais: &str) -> Erro {
        let oque = if e.to_string().contains("empresas.cnpj") { "CNPJ" } else { "nome" };
        repetido(e, &format!("Já existe uma empresa com esse {oque}.{mais}"))
    }
}

/// Os dois últimos são dígitos de conferência. Desde julho de 2026, os doze primeiros podem ter letras:
/// cada caractere vale o código ASCII menos 48, o que não muda nada para os números.
fn valido(x: &str) -> bool {
    let b = x.as_bytes();
    if b.len() != 14 || !b[..12].iter().all(|c| c.is_ascii_digit() || c.is_ascii_uppercase()) || !b[12..].iter().all(u8::is_ascii_digit)
        || b.iter().all(|c| *c == b[0]) { return false; }
    let digito = |n: usize| {
        let soma: u32 = b[..n].iter().rev().enumerate().map(|(i, c)| (*c - 48) as u32 * (i as u32 % 8 + 2)).sum();
        match soma % 11 { 0 | 1 => 0, r => 11 - r }
    };
    digito(12) == (b[12] - 48) as u32 && digito(13) == (b[13] - 48) as u32
}
pub fn com_pontos(x: &str) -> String {
    if x.len() != 14 || !x.is_ascii() { return x.to_owned(); }
    format!("{}.{}.{}/{}-{}", &x[..2], &x[2..5], &x[5..8], &x[8..12], &x[12..])
}

#[cfg(test)]
mod testes {
    use super::*;
    #[test]
    fn confere_o_cnpj_com_e_sem_letras() {
        // Números de exemplo, não são de clientes.
        for certo in ["11222333000181", "12ABC34501DE35"] { assert!(valido(certo), "{certo}"); }
        for ruim in ["11222333000182", "12ABC34501DE36", "00000000000000", "1122233300018", "112223330001811", "11222333000Á8"] { assert!(!valido(ruim), "{ruim}"); }
        assert_eq!(com_pontos("12ABC34501DE35"), "12.ABC.345/01DE-35");
    }
}
