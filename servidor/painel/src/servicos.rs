//! Pedidos de serviço do Windows, à espera do MixRemote Cliente. Ficam só na memória: reiniciar o painel esquece todos.
//!
//! O Cliente busca o pedido em uma conversa cifrada com a chave do servidor (`cofre`). Por isso só o servidor
//! verdadeiro manda, e uma resposta gravada não serve para outro pedido.
use serde_json::{json, Value};
use std::{collections::HashMap, sync::Mutex};

/// Sem o Cliente vir buscar neste prazo, o pedido é cancelado: não pode ser executado horas depois.
const BUSCAR: i64 = 60;
/// Prazo para o resultado. O Cliente espera até 30 segundos por serviço.
const TERMINAR: i64 = 300;
/// A lista mostrada é pedida de novo depois disto.
const LISTA_VELHA: i64 = 15;

#[derive(Clone)]
pub struct Mudanca { pub acao: i64, servico: String, fazer: String, criado: i64, entregue: Option<i64> }

#[derive(Default)]
struct Pc { listar: Option<i64>, entregue_lista: Option<i64>, lista: Option<(i64, Value)>, mudanca: Option<Mudanca>, erro: String, vez: String }

#[derive(Default)]
pub struct Servicos(Mutex<HashMap<String, Pc>>);

pub fn fazer_valido(x: &str) -> bool { matches!(x, "iniciar" | "parar" | "reiniciar") }

impl Servicos {
    /// O que a tela mostra. Pede uma lista nova quando a atual está velha.
    pub fn ver(&self, id: &str, t: i64) -> Value {
        let mut m = self.0.lock().unwrap();
        let p = m.entry(id.to_owned()).or_default();
        if p.lista.as_ref().is_none_or(|(em, _)| t - em >= LISTA_VELHA) && p.listar.is_none() {
            (p.listar, p.entregue_lista) = (Some(t), None);
        }
        // O Cliente antigo nunca vem buscar.
        let espera = p.listar.map_or(0, |d| t - d);
        json!({ "em": p.lista.as_ref().map(|x| x.0), "lista": p.lista.as_ref().map(|x| &x.1), "erro": p.erro, "demora": espera > BUSCAR,
            "mudanca": p.mudanca.as_ref().map(|x| json!({ "servico": x.servico, "fazer": x.fazer, "entregue": x.entregue.is_some() })) })
    }
    pub fn essencial(&self, id: &str, servico: &str) -> Option<bool> {
        let m = self.0.lock().unwrap();
        m.get(id)?.lista.as_ref()?.1.as_array()?.iter().find(|s| s["nome"] == servico)?["essencial"].as_bool()
    }
    pub fn ocupado(&self, id: &str) -> bool { self.0.lock().unwrap().get(id).is_some_and(|p| p.mudanca.is_some()) }
    pub fn pedir(&self, id: &str, acao: i64, servico: &str, fazer: &str, t: i64) {
        self.0.lock().unwrap().entry(id.to_owned()).or_default().mudanca =
            Some(Mudanca { acao, servico: servico.to_owned(), fazer: fazer.to_owned(), criado: t, entregue: None });
    }
    /// O aviso de que está ligado chega sem cifra: leva só "há algo para você".
    pub fn chama(&self, id: &str) -> bool {
        self.0.lock().unwrap().get(id).is_some_and(|p| p.listar.is_some() && p.entregue_lista.is_none() || p.mudanca.as_ref().is_some_and(|x| x.entregue.is_none()))
    }
    pub fn esquecer(&self, id: &str) { self.0.lock().unwrap().remove(id); }
    /// Entrega cada pedido uma vez só. `vez` veio na resposta anterior e muda a cada busca: sem ela, alguém na rede
    /// repetiria uma busca gravada do Cliente e gastaria o pedido no lugar dele.
    pub fn buscar(&self, id: &str, vez: &str, t: i64) -> Value {
        let mut m = self.0.lock().unwrap();
        let Some(p) = m.get_mut(id) else { return json!({}) };
        let certa = !p.vez.is_empty() && vez == p.vez;
        if certa || p.vez.is_empty() { p.vez = crate::seguranca::novo_token(); }
        if !certa { return json!({ "vez": p.vez }); }
        if let Some(x) = p.mudanca.as_mut().filter(|x| x.entregue.is_none()) {
            x.entregue = Some(t);
            return json!({ "acao": x.acao, "servico": x.servico, "fazer": x.fazer, "vez": p.vez });
        }
        if p.listar.is_some() && p.entregue_lista.is_none() {
            p.entregue_lista = Some(t);
            return json!({ "listar": true, "vez": p.vez });
        }
        json!({ "vez": p.vez })
    }
    /// `acao`: a mudança a que o resultado responde. Devolve `true` se era mesmo a esperada.
    pub fn resultado(&self, id: &str, acao: Option<i64>, vez: &str, lista: Option<Value>, erro: String, t: i64) -> bool {
        let mut m = self.0.lock().unwrap();
        let Some(p) = m.get_mut(id) else { return false };
        // Só vale resposta a algo que foi pedido.
        let mudou = acao.is_some() && p.mudanca.as_ref().is_some_and(|x| Some(x.acao) == acao && x.entregue.is_some());
        if !mudou && (acao.is_some() || p.entregue_lista.is_none() || vez != p.vez) { return false; }
        if mudou { p.mudanca = None; }
        if acao.is_none() { p.erro = erro; }
        if let Some(l) = lista { p.lista = Some((t, l)); (p.listar, p.entregue_lista) = (None, None); }
        else if acao.is_none() { (p.listar, p.entregue_lista) = (None, None); }
        mudou
    }
    /// Cancela o que passou do prazo. Devolve as mudanças canceladas, com o motivo.
    pub fn vencidos(&self, t: i64) -> Vec<(i64, &'static str)> {
        let mut m = self.0.lock().unwrap();
        let mut l = Vec::new();
        for p in m.values_mut() {
            if p.entregue_lista.is_some_and(|x| t - x > BUSCAR) { (p.listar, p.entregue_lista) = (None, None); }
            let motivo = match &p.mudanca {
                Some(x) if x.entregue.is_none() && t - x.criado > BUSCAR => "Cancelado: o computador não respondeu.",
                Some(x) if x.entregue.is_some_and(|e| t - e > TERMINAR) => "Sem resposta: confira o serviço no computador.",
                _ => continue,
            };
            l.extend(p.mudanca.take().map(|x| (x.acao, motivo)));
        }
        // Ninguém olha há dez minutos: solta a memória.
        m.retain(|_, p| p.mudanca.is_some() || p.listar.is_some_and(|x| t - x < 600) || p.lista.as_ref().is_some_and(|x| t - x.0 < 600));
        l
    }
}
