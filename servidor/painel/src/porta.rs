//! Limites da porta de rede. Sem eles, um aparelho sem senha prende conexões até acabar a memória do servidor.
use axum::serve::Listener;
use std::{collections::HashMap, future::Future, io, net::{IpAddr, SocketAddr}, pin::Pin, sync::{Arc, Mutex}, task::{Context, Poll}, time::Duration};
use tokio::{io::{AsyncRead, AsyncWrite, ReadBuf}, net::{TcpListener, TcpStream}, time::{sleep, Instant, Sleep}};

/// Conexões ao mesmo tempo de cada aparelho da rede. Os programas usam uma ou duas.
const MAX_POR_ENDERECO: usize = 64;
/// Sem mandar nem receber nada, a conexão é fechada.
const PARADA: Duration = Duration::from_secs(60);

type Abertas = Arc<Mutex<HashMap<IpAddr, usize>>>;

pub struct Porta { ouvir: TcpListener, abertas: Abertas }
impl Porta {
    pub fn nova(ouvir: TcpListener) -> Self { Porta { ouvir, abertas: Default::default() } }
}

pub struct Ligacao { tcp: TcpStream, prazo: Pin<Box<Sleep>>, de: IpAddr, abertas: Abertas }

impl Listener for Porta {
    type Io = Ligacao;
    type Addr = SocketAddr;
    async fn accept(&mut self) -> (Ligacao, SocketAddr) {
        loop {
            let (tcp, a) = Listener::accept(&mut self.ouvir).await;
            let de = a.ip().to_canonical();
            let mut m = self.abertas.lock().unwrap();
            let n = m.entry(de).or_insert(0);
            // O próprio computador fica fora do limite: outro usuário do Windows não tranca o administrador.
            if *n >= MAX_POR_ENDERECO && !de.is_loopback() { continue; }
            *n += 1;
            return (Ligacao { tcp, prazo: Box::pin(sleep(PARADA)), de, abertas: self.abertas.clone() }, a);
        }
    }
    fn local_addr(&self) -> io::Result<SocketAddr> { self.ouvir.local_addr() }
}

impl Drop for Ligacao {
    fn drop(&mut self) {
        let mut m = self.abertas.lock().unwrap();
        if let Some(n) = m.get_mut(&self.de) {
            *n -= 1;
            if *n == 0 { m.remove(&self.de); }
        }
    }
}

impl Ligacao {
    fn vigiar<T>(&mut self, cx: &mut Context<'_>, r: Poll<io::Result<T>>) -> Poll<io::Result<T>> {
        if r.is_ready() {
            self.prazo.as_mut().reset(Instant::now() + PARADA);
        } else if self.prazo.as_mut().poll(cx).is_ready() {
            return Poll::Ready(Err(io::ErrorKind::TimedOut.into()));
        }
        r
    }
}
impl AsyncRead for Ligacao {
    fn poll_read(mut self: Pin<&mut Self>, cx: &mut Context<'_>, b: &mut ReadBuf<'_>) -> Poll<io::Result<()>> {
        let r = Pin::new(&mut self.tcp).poll_read(cx, b);
        self.vigiar(cx, r)
    }
}
impl AsyncWrite for Ligacao {
    fn poll_write(mut self: Pin<&mut Self>, cx: &mut Context<'_>, b: &[u8]) -> Poll<io::Result<usize>> {
        let r = Pin::new(&mut self.tcp).poll_write(cx, b);
        self.vigiar(cx, r)
    }
    fn poll_flush(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> { Pin::new(&mut self.tcp).poll_flush(cx) }
    fn poll_shutdown(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> { Pin::new(&mut self.tcp).poll_shutdown(cx) }
}
