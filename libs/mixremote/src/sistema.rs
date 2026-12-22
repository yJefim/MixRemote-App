//! Dados do computador enviados ao portal na identificação.

#[cfg(windows)]
pub fn versao() -> String {
    #[repr(C)]
    struct Versao { tamanho: u32, maior: u32, menor: u32, compilacao: u32, plataforma: u32, pacote: [u16; 128] }
    #[link(name = "ntdll")]
    extern "system" {
        fn RtlGetVersion(v: *mut Versao) -> i32;
    }
    let mut v = Versao { tamanho: std::mem::size_of::<Versao>() as u32, maior: 0, menor: 0, compilacao: 0, plataforma: 0, pacote: [0; 128] };
    unsafe { RtlGetVersion(&mut v) };
    // O Windows 11 ainda se identifica como 10; o que muda é a compilação.
    let nome = match (v.maior, v.compilacao) {
        (10, c) if c >= 22000 => "11".to_owned(),
        (10, _) => "10".to_owned(),
        _ => format!("{}.{}", v.maior, v.menor),
    };
    format!("Windows {nome} (compilação {})", v.compilacao)
}

#[cfg(not(windows))]
pub fn versao() -> String {
    std::env::consts::OS.to_owned()
}

pub fn nome() -> String {
    std::env::var("COMPUTERNAME").ok().filter(|n| !n.is_empty()).unwrap_or_else(|| "Computador".into())
}

/// Endereço deste computador na rede usada para chegar ao portal. Nenhum dado é enviado.
pub async fn ip_local(portal: &crate::endereco::Portal) -> Option<String> {
    let s = tokio::net::UdpSocket::bind("0.0.0.0:0").await.ok()?;
    s.connect(portal.host_e_porta()).await.ok()?;
    Some(s.local_addr().ok()?.ip().to_string())
}
