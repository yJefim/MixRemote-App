//! Quem pode entrar agora. Regra única: só entra quem usa a senha de um pedido liberado pelo portal,
//! ou quem volta para uma sessão que começou assim.
use crate::senha::{Senha, VALIDADE};
use anyhow::{bail, Result};
use std::time::{Duration, Instant};

/// Espera pela volta de uma sessão que caiu. O RustDesk guarda a sessão por 30 s.
const VOLTA: Duration = Duration::from_secs(35);

struct Pendente {
    pedido: String,
    tecnico: String,
    vence: Instant,
}

struct Ativo {
    pedido: String,
    tecnico: String,
    /// Identifica a sessão do RustDesk: tela, arquivos e reconexões usam a mesma.
    sessao: String,
    conexoes: Vec<i32>,
    vazio_desde: Option<Instant>,
    encerrado: bool,
}

#[derive(Default)]
pub struct Acessos {
    pendente: Option<Pendente>,
    ativos: Vec<Ativo>,
}

#[derive(Debug, PartialEq)]
pub enum Autorizacao {
    /// Primeira conexão do pedido: a senha acabou de ser gasta.
    Inicio { pedido: String, tecnico: String },
    /// Outra conexão da mesma sessão.
    Mesma { tecnico: String },
}

impl Acessos {
    /// Só um pedido por vez espera a conexão. Um novo clique do mesmo técnico substitui o anterior.
    pub fn liberar(&mut self, pedido: &str, tecnico: &str, agora: Instant) -> Result<Senha> {
        if pedido.is_empty() || tecnico.trim().is_empty() {
            bail!("Pedido inválido");
        }
        if self.ativos.iter().any(|a| a.pedido == pedido) {
            bail!("Este pedido já foi usado");
        }
        if self.pendente.as_ref().map_or(false, |p| p.vence > agora && p.tecnico != tecnico) {
            bail!("Outro técnico está iniciando um acesso. Tente de novo em instantes");
        }
        let senha = Senha::sortear()?;
        self.pendente = Some(Pendente { pedido: pedido.into(), tecnico: tecnico.trim().into(), vence: agora + VALIDADE });
        Ok(senha)
    }

    /// Há senha válida ou sessão em andamento? Se não houver, nem vale a pena ouvir quem bate à porta.
    pub fn aceita_conexao(&self, agora: Instant) -> bool {
        self.pendente.as_ref().map_or(false, |p| p.vence > agora) || self.ativos.iter().any(|a| !a.encerrado)
    }

    /// Chamado depois que o RustDesk conferiu a senha. `None`: recusar a conexão.
    pub fn autorizar(&mut self, sessao: &str, conexao: i32, agora: Instant) -> Option<Autorizacao> {
        if let Some(a) = self.ativos.iter_mut().find(|a| a.sessao == sessao && !a.encerrado) {
            if a.vazio_desde.map_or(true, |v| agora < v + VOLTA) {
                a.vazio_desde = None;
                a.conexoes.push(conexao);
                return Some(Autorizacao::Mesma { tecnico: a.tecnico.clone() });
            }
        }
        let p = self.pendente.take().filter(|p| p.vence > agora)?;
        self.ativos.push(Ativo {
            pedido: p.pedido.clone(),
            tecnico: p.tecnico.clone(),
            sessao: sessao.into(),
            conexoes: vec![conexao],
            vazio_desde: None,
            encerrado: false,
        });
        Some(Autorizacao::Inicio { pedido: p.pedido, tecnico: p.tecnico })
    }

    pub fn conexao_fechada(&mut self, conexao: i32, agora: Instant) {
        for a in &mut self.ativos {
            let antes = a.conexoes.len();
            a.conexoes.retain(|c| *c != conexao);
            if antes > 0 && a.conexoes.is_empty() {
                a.vazio_desde = Some(agora);
            }
        }
    }

    /// A sessão terminou de propósito: não esperar volta.
    pub fn sessao_finalizada(&mut self, sessao: &str) {
        self.ativos.iter_mut().filter(|a| a.sessao == sessao).for_each(|a| a.encerrado = true);
    }

    /// Encerra um pedido, ou todos. Devolve as conexões a derrubar.
    pub fn encerrar(&mut self, pedido: Option<&str>) -> Vec<i32> {
        let alvo = |p: &str| pedido.map_or(true, |x| x == p);
        if self.pendente.as_ref().map_or(false, |p| alvo(&p.pedido)) {
            self.pendente = None;
        }
        let mut conexoes = vec![];
        for a in self.ativos.iter_mut().filter(|a| alvo(&a.pedido)) {
            a.encerrado = true;
            conexoes.extend(&a.conexoes);
        }
        conexoes
    }

    /// Verdadeiro se a senha acabou de vencer sem uso.
    pub fn vencer(&mut self, agora: Instant) -> bool {
        let venceu = self.pendente.as_ref().map_or(false, |p| p.vence <= agora);
        if venceu {
            self.pendente = None;
        }
        venceu
    }

    pub fn ha_pendente(&self) -> bool {
        self.pendente.is_some()
    }

    /// Retira e devolve os pedidos que terminaram.
    pub fn recolher(&mut self, agora: Instant) -> Vec<String> {
        let acabou = |a: &Ativo| {
            a.conexoes.is_empty() && (a.encerrado || a.vazio_desde.map_or(false, |v| agora >= v + VOLTA))
        };
        let fim = self.ativos.iter().filter(|a| acabou(a)).map(|a| a.pedido.clone()).collect();
        self.ativos.retain(|a| !acabou(a));
        fim
    }

    pub fn pedidos_ativos(&self) -> Vec<String> {
        self.ativos.iter().map(|a| a.pedido.clone()).collect()
    }

    pub fn tecnico_da_conexao(&self, conexao: i32) -> Option<String> {
        self.ativos.iter().find(|a| a.conexoes.contains(&conexao)).map(|a| a.tecnico.clone())
    }

    pub fn pedido_da_conexao(&self, conexao: i32) -> Option<String> {
        self.ativos.iter().find(|a| a.conexoes.contains(&conexao)).map(|a| a.pedido.clone())
    }

    /// Nomes de quem está conectado, sem repetir.
    pub fn tecnicos(&self) -> Vec<String> {
        let mut nomes: Vec<String> =
            self.ativos.iter().filter(|a| !a.conexoes.is_empty()).map(|a| a.tecnico.clone()).collect();
        nomes.sort();
        nomes.dedup();
        nomes
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    const S: Duration = Duration::from_secs(1);

    #[test]
    fn sem_pedido_ninguem_entra() {
        let mut a = Acessos::default();
        assert!(!a.aceita_conexao(Instant::now()));
        assert_eq!(a.autorizar("s", 1, Instant::now()), None);
        assert!(a.liberar("", "Técnico Um", Instant::now()).is_err());
        assert!(a.liberar("p", " ", Instant::now()).is_err());
    }

    #[test]
    fn senha_vale_uma_vez_e_por_sessenta_segundos() {
        let (mut a, t) = (Acessos::default(), Instant::now());
        a.liberar("p1", "Técnico Um", t).unwrap();
        assert!(!a.vencer(t + 59 * S));
        assert!(matches!(a.autorizar("s1", 1, t + 59 * S), Some(Autorizacao::Inicio { pedido, .. }) if pedido == "p1"));
        // Outra sessão com a mesma senha não entra.
        assert_eq!(a.autorizar("s2", 2, t + 59 * S), None);
        assert!(a.liberar("p1", "Técnico Um", t).is_err());

        a.liberar("p2", "Técnico Um", t).unwrap();
        // Mesmo que o relógio que limpa a senha atrase, o prazo vale.
        assert_eq!(a.autorizar("s3", 3, t + 60 * S), None);
        a.liberar("p3", "Técnico Um", t).unwrap();
        assert!(a.vencer(t + 60 * S));
        assert!(!a.ha_pendente());
    }

    #[test]
    fn um_pedido_pendente_por_vez() {
        let (mut a, t) = (Acessos::default(), Instant::now());
        let s1 = a.liberar("p1", "Técnico Um", t).unwrap();
        assert!(a.liberar("p2", "Técnico Dois", t).is_err());
        let s2 = a.liberar("p3", "Técnico Um", t).unwrap();
        assert_ne!(s1.expor(), s2.expor());
        assert!(matches!(a.autorizar("s", 1, t), Some(Autorizacao::Inicio { pedido, .. }) if pedido == "p3"));
        a.liberar("p4", "Técnico Dois", t).unwrap();
        assert!(a.liberar("p5", "Técnico Um", t + 61 * S).is_ok());
    }

    #[test]
    fn arquivos_e_queda_continuam_a_mesma_sessao() {
        let (mut a, t) = (Acessos::default(), Instant::now());
        a.liberar("p", "Técnico Um", t).unwrap();
        a.autorizar("s", 1, t).unwrap();
        assert!(matches!(a.autorizar("s", 2, t), Some(Autorizacao::Mesma { .. })));
        assert_eq!(a.tecnicos(), ["Técnico Um"]);
        assert_eq!(a.tecnico_da_conexao(2).as_deref(), Some("Técnico Um"));
        a.conexao_fechada(1, t);
        a.conexao_fechada(2, t);
        assert!(a.recolher(t + 34 * S).is_empty());
        assert!(matches!(a.autorizar("s", 3, t + 34 * S), Some(Autorizacao::Mesma { .. })));
        a.conexao_fechada(3, t + 40 * S);
        assert_eq!(a.autorizar("s", 4, t + 75 * S), None);
        assert_eq!(a.recolher(t + 75 * S), ["p"]);
        assert!(!a.aceita_conexao(t + 75 * S));
    }

    #[test]
    fn encerrar_derruba_e_impede_a_volta() {
        let (mut a, t) = (Acessos::default(), Instant::now());
        for (p, s, c) in [("p1", "s1", 1), ("p2", "s2", 2)] {
            a.liberar(p, "Técnico Um", t).unwrap();
            a.autorizar(s, c, t).unwrap();
        }
        assert_eq!(a.encerrar(Some("p1")), [1]);
        assert_eq!(a.autorizar("s1", 9, t), None);
        a.conexao_fechada(1, t);
        assert_eq!(a.recolher(t), ["p1"]);
        a.liberar("p3", "Técnico Um", t).unwrap();
        assert_eq!(a.encerrar(None), [2]);
        assert!(!a.ha_pendente());
        a.conexao_fechada(2, t);
        assert_eq!(a.recolher(t), ["p2"]);
    }

    #[test]
    fn fim_de_proposito_nao_espera() {
        let (mut a, t) = (Acessos::default(), Instant::now());
        a.liberar("p", "Técnico Um", t).unwrap();
        a.autorizar("s", 1, t).unwrap();
        a.sessao_finalizada("s");
        assert!(a.recolher(t).is_empty());
        a.conexao_fechada(1, t);
        assert_eq!(a.recolher(t), ["p"]);
    }
}
