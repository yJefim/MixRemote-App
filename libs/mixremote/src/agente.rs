//! Programa do cliente: ligação permanente com o portal.
use crate::{
    acesso::{Acessos, Autorizacao}, endereco::Portal, identidade::Identidade, protocolo::{self, DoPortal}, senha::Senha, sistema,
};
use anyhow::{bail, Context, Result};
use futures_util::{SinkExt, StreamExt};
use std::{collections::VecDeque, path::PathBuf, sync::{Arc, Mutex}, time::{Duration, Instant}};
use tokio::{sync::mpsc, time::timeout};
use tokio_tungstenite::{connect_async_tls_with_config, tungstenite::{protocol::WebSocketConfig, Message}, Connector};

/// O portal envia um sinal a cada 10 s; o silêncio indica rede caída.
const SILENCIO: Duration = Duration::from_secs(35);
const ESPERA_MAXIMA: Duration = Duration::from_secs(60);
/// Computador que o portal não reconhece: insiste pouco, sem desistir.
const ESPERA_RECUSADO: Duration = Duration::from_secs(600);

/// O que o módulo precisa do RustDesk.
pub trait Rustdesk: Send + Sync + 'static {
    fn id(&self) -> String;
    /// Troca a senha de uso único aceita pelo RustDesk. `None`: nenhuma senha vale.
    fn definir_senha(&self, senha: Option<&Senha>);
    fn derrubar(&self, conexoes: Vec<i32>);
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Estado {
    pub autorizado: bool,
    pub online: bool,
    pub ocupado: bool,
    pub empresa: String,
    pub erro: String,
}

enum Comando {
    Cadastrar { codigo: String, usuario: String },
    Revogar,
    /// Há aviso de sessão para enviar.
    Avisos,
}

struct Interno<R> {
    portal: Portal,
    caminho: PathBuf,
    rustdesk: R,
    acessos: Mutex<Acessos>,
    /// Avisos de sessão (pedido, início) que ainda não chegaram ao portal.
    avisos: Mutex<VecDeque<(String, bool)>>,
    estado: Mutex<Estado>,
    comandos: mpsc::UnboundedSender<Comando>,
}

pub struct Agente<R>(Arc<Interno<R>>);

impl<R> Clone for Agente<R> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

enum Fim {
    Revogado,
    Recusado(String),
}

impl<R: Rustdesk> Agente<R> {
    /// Começa a trabalhar. Precisa ser chamado dentro de um runtime do Tokio.
    pub fn iniciar(portal: Portal, caminho: PathBuf, rustdesk: R) -> Self {
        let (tx, rx) = mpsc::unbounded_channel();
        let eu = Self(Arc::new(Interno {
            portal,
            caminho,
            rustdesk,
            acessos: Default::default(),
            avisos: Default::default(),
            estado: Default::default(),
            comandos: tx,
        }));
        eu.0.rustdesk.definir_senha(None);
        tokio::spawn(eu.clone().relogio());
        tokio::spawn(eu.clone().manter_online(rx));
        eu
    }

    // ---- chamados pela interface ----

    pub fn estado(&self) -> Estado {
        self.0.estado.lock().unwrap().clone()
    }

    pub fn tecnicos(&self) -> Vec<String> {
        self.0.acessos.lock().unwrap().tecnicos()
    }

    /// Só chame depois do aceite do termo.
    pub fn cadastrar(&self, codigo: String, usuario: String) {
        self.mudar(|e| (e.ocupado, e.erro) = (true, String::new()));
        let _ = self.0.comandos.send(Comando::Cadastrar { codigo, usuario });
    }

    pub fn revogar(&self) {
        // Não espera a rede: o acesso acaba agora.
        self.encerrar(None);
        let _ = self.0.comandos.send(Comando::Revogar);
    }

    // ---- chamados pelas conexões do RustDesk ----

    pub fn aceita_conexao(&self) -> bool {
        self.0.acessos.lock().unwrap().aceita_conexao(Instant::now())
    }

    /// Nome do técnico, ou `None` para recusar.
    pub fn autorizar(&self, sessao: &str, conexao: i32) -> Option<String> {
        let mut acessos = self.0.acessos.lock().unwrap();
        let r = acessos.autorizar(sessao, conexao, Instant::now());
        // A trava segura a troca de senha até aqui: não há como apagar a de um pedido mais novo.
        if !acessos.ha_pendente() {
            self.0.rustdesk.definir_senha(None);
        }
        drop(acessos);
        match r? {
            Autorizacao::Inicio { pedido, tecnico } => {
                self.avisar(pedido, true);
                Some(tecnico)
            }
            Autorizacao::Mesma { tecnico } => Some(tecnico),
        }
    }

    pub fn tecnico_da_conexao(&self, conexao: i32) -> Option<String> {
        self.0.acessos.lock().unwrap().tecnico_da_conexao(conexao)
    }

    pub fn conexao_fechada(&self, conexao: i32) {
        self.0.acessos.lock().unwrap().conexao_fechada(conexao, Instant::now());
        self.recolher();
    }

    pub fn sessao_finalizada(&self, sessao: &str) {
        self.0.acessos.lock().unwrap().sessao_finalizada(sessao);
        self.recolher();
    }

    /// Encerra o pedido inteiro a que esta conexão pertence.
    pub fn encerrar_da_conexao(&self, conexao: i32) {
        let pedido = self.0.acessos.lock().unwrap().pedido_da_conexao(conexao);
        if let Some(p) = pedido {
            self.encerrar(Some(&p));
        }
    }

    // ---- interno ----

    fn mudar(&self, f: impl FnOnce(&mut Estado)) {
        f(&mut self.0.estado.lock().unwrap());
    }

    fn avisar(&self, pedido: String, inicio: bool) {
        self.0.avisos.lock().unwrap().push_back((pedido, inicio));
        let _ = self.0.comandos.send(Comando::Avisos);
    }

    fn recolher(&self) {
        let fim = self.0.acessos.lock().unwrap().recolher(Instant::now());
        fim.into_iter().for_each(|p| self.avisar(p, false));
    }

    fn encerrar(&self, pedido: Option<&str>) {
        let mut acessos = self.0.acessos.lock().unwrap();
        let conexoes = acessos.encerrar(pedido);
        if !acessos.ha_pendente() {
            self.0.rustdesk.definir_senha(None);
        }
        drop(acessos);
        if !conexoes.is_empty() {
            self.0.rustdesk.derrubar(conexoes);
        }
        self.recolher();
    }

    fn liberar(&self, pedido: &str, tecnico: &str) -> Result<Senha> {
        let mut acessos = self.0.acessos.lock().unwrap();
        let senha = acessos.liberar(pedido, tecnico, Instant::now())?;
        self.0.rustdesk.definir_senha(Some(&senha));
        Ok(senha)
    }

    /// Vence senhas e sessões mesmo sem ligação com o portal.
    async fn relogio(self) {
        loop {
            tokio::time::sleep(Duration::from_millis(500)).await;
            {
                let mut acessos = self.0.acessos.lock().unwrap();
                if acessos.vencer(Instant::now()) {
                    self.0.rustdesk.definir_senha(None);
                }
            }
            self.recolher();
        }
    }

    fn esquecer(&self, erro: &str) {
        self.encerrar(None);
        self.0.avisos.lock().unwrap().clear();
        let mut erro = erro.to_owned();
        if let Err(e) = Identidade::apagar(&self.0.caminho) {
            log::error!("MixRemote: não foi possível apagar a identidade: {e}");
            erro = "Não foi possível apagar a autorização. Reinicie o computador e tente de novo".into();
        }
        self.mudar(|e| *e = Estado { erro, ..Default::default() });
    }

    async fn manter_online(self, mut rx: mpsc::UnboundedReceiver<Comando>) {
        let mut espera = Duration::from_secs(1);
        let mut cadastro: Option<(String, String)> = None;
        loop {
            let identidade = match Identidade::ler(&self.0.caminho) {
                Ok(i) => i,
                Err(e) => {
                    log::error!("MixRemote: {e:#}");
                    self.mudar(|s| s.erro = "A autorização deste computador está danificada. Informe um novo código de instalação".into());
                    None
                }
            };
            let identidade = match (identidade, &cadastro) {
                (_, Some(_)) => match Identidade::nova() {
                    Ok(i) => i,
                    Err(e) => {
                        cadastro = None;
                        self.mudar(|s| (s.ocupado, s.erro) = (false, format!("{e:#}")));
                        continue;
                    }
                },
                (Some(i), None) => i,
                (None, None) => match rx.recv().await {
                    None => return,
                    Some(Comando::Cadastrar { codigo, usuario }) => {
                        cadastro = Some((codigo, usuario));
                        continue;
                    }
                    Some(Comando::Revogar) => {
                        self.esquecer("");
                        continue;
                    }
                    Some(Comando::Avisos) => continue,
                },
            };
            let confirmada = identidade.confirmada;
            if confirmada && cadastro.is_none() {
                self.mudar(|s| s.autorizado = true);
            }
            let mut entrou = false;
            let r = self.atender(identidade, &mut cadastro, &mut rx, &mut entrou).await;
            self.mudar(|s| (s.online, s.ocupado) = (false, false));
            match r {
                Ok(Fim::Revogado) => {
                    self.esquecer("");
                    continue;
                }
                Ok(Fim::Recusado(motivo)) if !confirmada => {
                    self.esquecer(&motivo);
                    continue;
                }
                Ok(Fim::Recusado(motivo)) => {
                    log::warn!("MixRemote: o portal não reconhece este computador");
                    self.mudar(|s| s.erro = motivo);
                    espera = ESPERA_RECUSADO;
                }
                Err(e) => {
                    log::warn!("MixRemote: sem ligação com o portal: {e:#}");
                    if cadastro.take().is_some() {
                        // O código não chegou a ser enviado: a pessoa pode tentar de novo.
                        self.mudar(|s| s.erro = "Não foi possível falar com o portal. Verifique a internet e tente de novo".into());
                        continue;
                    }
                    espera = if entrou { Duration::from_secs(1) } else { (espera * 2).min(ESPERA_MAXIMA) };
                }
            }
            // Um pouco de sorteio evita que todos voltem juntos quando o portal reinicia.
            let mut b = [0u8; 1];
            let _ = ring::rand::SecureRandom::fill(&ring::rand::SystemRandom::new(), &mut b);
            let ate = tokio::time::Instant::now() + espera + espera.mul_f32(b[0] as f32 / 512.0);
            loop {
                tokio::select! {
                    _ = tokio::time::sleep_until(ate) => break,
                    c = rx.recv() => match c {
                        None => return,
                        Some(Comando::Avisos) => {}
                        Some(Comando::Cadastrar { codigo, usuario }) => { cadastro = Some((codigo, usuario)); break }
                        Some(Comando::Revogar) => { self.esquecer(""); break }
                    }
                }
            }
        }
    }

    async fn atender(
        &self,
        mut identidade: Identidade,
        cadastro: &mut Option<(String, String)>,
        rx: &mut mpsc::UnboundedReceiver<Comando>,
        entrou: &mut bool,
    ) -> Result<Fim> {
        let portal = &self.0.portal;
        let mut limite = WebSocketConfig::default();
        limite.max_message_size = Some(64 * 1024);
        limite.max_frame_size = Some(64 * 1024);
        let tls = Connector::Rustls(Arc::new(crate::tls::configuracao()?));
        let ligar = connect_async_tls_with_config(portal.ws("/ws/agente"), Some(limite), true, Some(tls));
        let (ws, _) = timeout(Duration::from_secs(20), ligar).await.context("tempo esgotado")??;
        let (mut saida, mut chegada) = ws.split();
        let rustdesk_id = self.0.rustdesk.id();
        let mut conferir = tokio::time::interval(Duration::from_secs(5));
        let mut ultimo_sinal = Instant::now();

        loop {
            tokio::select! {
                m = chegada.next() => {
                    ultimo_sinal = Instant::now();
                    let texto = match m.context("o portal encerrou a ligação")?? {
                        Message::Text(t) => t,
                        Message::Close(_) => bail!("o portal encerrou a ligação"),
                        _ => continue,
                    };
                    match protocolo::ler(&texto)? {
                        DoPortal::Desafio(nonce) if !*entrou => {
                            let (sistema, ip) = (sistema::versao(), sistema::ip_local(portal).await.unwrap_or_default());
                            let c = protocolo::Computador { sistema: &sistema, ip_local: &ip, rustdesk_id: &rustdesk_id };
                            let nome = sistema::nome();
                            let r = cadastro.take();
                            if r.is_some() {
                                // Gravada antes do envio: se a resposta se perder, a próxima ligação usa `entrar`.
                                identidade.gravar(&self.0.caminho).context("não foi possível gravar a identidade")?;
                            }
                            let r = r.as_ref().map(|(codigo, usuario)| protocolo::Cadastro { codigo, nome: &nome, usuario });
                            saida.send(Message::text(protocolo::identificar(&identidade, &nonce, &c, r))).await?;
                        }
                        DoPortal::Pronto { empresa } if !*entrou => {
                            if !identidade.confirmada {
                                identidade.confirmada = true;
                                identidade.gravar(&self.0.caminho)?;
                            }
                            *entrou = true;
                            self.mudar(|s| *s = Estado { autorizado: true, online: true, empresa, ..Default::default() });
                            self.reafirmar();
                            self.enviar_avisos(&mut saida).await?;
                        }
                        DoPortal::Erro { codigo, erro } => match codigo.as_str() {
                            // Só estes dois significam que o portal não aceita este computador.
                            "desconhecido" | "codigo" => return Ok(Fim::Recusado(erro)),
                            _ if !identidade.confirmada => return Ok(Fim::Recusado(erro)),
                            _ => bail!("o portal recusou: {codigo}"),
                        },
                        DoPortal::Revogado => return Ok(Fim::Revogado),
                        DoPortal::Liberar { pedido, tecnico } if *entrou => {
                            match self.liberar(&pedido, &tecnico) {
                                Ok(senha) => saida.send(Message::text(protocolo::liberado(&pedido, &senha).as_str())).await?,
                                Err(e) => saida.send(Message::text(protocolo::negado(&pedido, &e.to_string()))).await?,
                            }
                        }
                        DoPortal::Encerrar { pedido } if *entrou => self.encerrar(Some(&pedido)),
                        _ => {}
                    }
                }
                c = rx.recv() => match c.context("programa encerrando")? {
                    Comando::Avisos if *entrou => self.enviar_avisos(&mut saida).await?,
                    Comando::Avisos => {}
                    Comando::Revogar => {
                        let _ = timeout(Duration::from_secs(2), saida.close()).await;
                        return Ok(Fim::Revogado);
                    }
                    Comando::Cadastrar { .. } => self.mudar(|s| s.ocupado = false),
                },
                _ = conferir.tick() => {
                    if ultimo_sinal.elapsed() > SILENCIO { bail!("o portal parou de responder"); }
                    // O hbbs pode trocar o número em caso de conflito: identifica-se de novo.
                    if self.0.rustdesk.id() != rustdesk_id { bail!("o número deste computador mudou"); }
                }
            }
        }
    }

    /// Depois de uma queda, o portal precisa saber quais sessões continuam.
    fn reafirmar(&self) {
        let ativos = self.0.acessos.lock().unwrap().pedidos_ativos();
        let mut avisos = self.0.avisos.lock().unwrap();
        for p in ativos {
            if !avisos.iter().any(|(a, _)| *a == p) {
                avisos.push_back((p, true));
            }
        }
    }

    async fn enviar_avisos<S>(&self, saida: &mut S) -> Result<()>
    where
        S: SinkExt<Message> + Unpin,
        S::Error: std::error::Error + Send + Sync + 'static,
    {
        loop {
            let Some((pedido, inicio)) = self.0.avisos.lock().unwrap().front().cloned() else { return Ok(()) };
            // Só sai da fila depois de enviado: se a ligação cair, vai na próxima.
            saida.send(Message::text(protocolo::sessao(&pedido, inicio))).await?;
            self.0.avisos.lock().unwrap().pop_front();
        }
    }
}
