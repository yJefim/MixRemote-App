//! Troca do ID de um computador. O administrador pede, o MixRemote Cliente troca e confirma, e o cadastro acompanha.
//! Fica só na memória: reiniciar o painel esquece o pedido, e o computador continua com o ID que tiver.
use serde_json::{json, Value};
use std::{collections::HashMap, sync::Mutex};

/// O Cliente avisa a cada 15 segundos. Sem buscar neste prazo, o pedido é cancelado.
const BUSCAR: i64 = 60;
/// O Cliente espera até 45 segundos o servidor de IDs aceitar.
const TERMINAR: i64 = 90;
/// A tela mostra o erro por este tempo.
const MOSTRAR: i64 = 300;
/// Mesma chave com outro ID, e o ID antigo continua dando sinal: é uma cópia do Windows, não uma troca.
const COPIA: i64 = 120;

struct Troca { novo: String, criado: i64, entregue: Option<i64>, erro: Option<(i64, String)> }
#[derive(Default)]
pub struct Trocas { pedidos: Mutex<HashMap<String, Troca>>, avistados: Mutex<HashMap<String, i64>> }

/// Só números, como os IDs que o programa cria: dá para ditar por telefone.
pub fn novo_valido(id: &str) -> bool { (6..=10).contains(&id.len()) && !id.starts_with('0') && id.bytes().all(|c| c.is_ascii_digit()) }

impl Trocas {
    pub fn pedir(&self, id: &str, novo: &str, t: i64) {
        self.pedidos.lock().unwrap().insert(id.to_owned(), Troca { novo: novo.to_owned(), criado: t, entregue: None, erro: None });
    }
    pub fn esquecer(&self, id: &str) { self.pedidos.lock().unwrap().remove(id); }
    /// Há uma troca em andamento neste computador, ou para este número?
    pub fn ocupado(&self, id: &str, t: i64) -> bool {
        let mut m = self.pedidos.lock().unwrap();
        Self::vencer(&mut m, t);
        m.iter().any(|(de, x)| x.erro.is_none() && (de == id || x.novo == id))
    }
    pub fn chama(&self, id: &str, t: i64) -> bool {
        let mut m = self.pedidos.lock().unwrap();
        Self::vencer(&mut m, t);
        m.get(id).is_some_and(|x| x.entregue.is_none() && x.erro.is_none())
    }
    /// Entrega o pedido uma vez só.
    pub fn buscar(&self, id: &str, t: i64) -> Option<String> {
        let mut m = self.pedidos.lock().unwrap();
        Self::vencer(&mut m, t);
        let x = m.get_mut(id).filter(|x| x.entregue.is_none() && x.erro.is_none())?;
        x.entregue = Some(t);
        Some(x.novo.clone())
    }
    pub fn falhou(&self, id: &str, motivo: &str, t: i64) {
        if let Some(x) = self.pedidos.lock().unwrap().get_mut(id).filter(|x| x.entregue.is_some() && x.erro.is_none()) {
            x.erro = Some((t, if motivo.is_empty() { "O computador não conseguiu trocar o ID.".into() } else { motivo.to_owned() }));
        }
    }
    /// O computador confirma que passou de `de` para `novo`. Só vale se foi pedido e entregue.
    pub fn confirmar(&self, de: &str, novo: &str) -> bool {
        let mut m = self.pedidos.lock().unwrap();
        let certo = m.get(de).is_some_and(|x| x.entregue.is_some() && x.novo == novo);
        if certo { m.remove(de); }
        certo
    }
    pub fn ver(&self, id: &str, t: i64) -> Value {
        let mut m = self.pedidos.lock().unwrap();
        Self::vencer(&mut m, t);
        m.get(id).map_or(Value::Null, |x| json!({ "novo": x.novo, "erro": x.erro.as_ref().map(|e| &e.1) }))
    }
    fn vencer(m: &mut HashMap<String, Troca>, t: i64) {
        for x in m.values_mut().filter(|x| x.erro.is_none()) {
            let motivo = match x.entregue {
                None if t - x.criado > BUSCAR => "O computador não respondeu ao pedido.",
                // Um Cliente anterior à beta 0.12.0 busca o pedido e não entende.
                Some(e) if t - e > TERMINAR => "O computador não confirmou a troca. Atualize o MixRemote Cliente dele e tente de novo.",
                _ => continue,
            };
            x.erro = Some((t, motivo.into()));
        }
        m.retain(|_, x| x.erro.as_ref().is_none_or(|e| t - e.0 < MOSTRAR));
    }
    /// Um computador conhecido apareceu com outro ID enquanto o antigo ainda conta como ligado. `false`: já esperou, é uma cópia.
    pub fn esperar(&self, novo: &str, t: i64) -> bool {
        let mut m = self.avistados.lock().unwrap();
        if m.len() > 1000 { m.clear(); }
        t - *m.entry(novo.to_owned()).or_insert(t) <= COPIA
    }
    pub fn reconhecido(&self, novo: &str) { self.avistados.lock().unwrap().remove(novo); }
}
