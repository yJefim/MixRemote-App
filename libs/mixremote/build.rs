//! Confere as variáveis da geração e as grava no programa. Sem elas, a geração falha.
//! Nenhum destes valores é segredo: todos podem ser lidos por quem tiver o programa.
use std::env;

fn obrigatoria(nome: &str, exemplo: &str) -> String {
    println!("cargo:rerun-if-env-changed={nome}");
    let v = env::var(nome).unwrap_or_default().trim().to_owned();
    if v.is_empty() {
        falhar(&format!("falta a variável {nome} (exemplo fictício: {exemplo})"));
    }
    v
}

fn falhar(motivo: &str) -> ! {
    eprintln!("\nMixRemote: {motivo}. Veja mixremote/exemplo.env\n");
    std::process::exit(1);
}

fn host_valido(h: &str) -> bool {
    !h.is_empty() && h.chars().all(|c| c.is_ascii_alphanumeric() || ".-".contains(c))
}

/// Separa `host[:porta]`. IPv6 literal não é aceito.
fn host_e_porta(s: &str) -> Option<&str> {
    let (host, porta) = s.split_once(':').unwrap_or((s, "1"));
    (host_valido(host) && porta.parse::<u16>().map_or(false, |p| p > 0)).then_some(host)
}

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    let variante = obrigatoria("MIXREMOTE_VARIANTE", "cliente");
    if variante != "tecnico" && variante != "cliente" {
        falhar("MIXREMOTE_VARIANTE deve ser tecnico ou cliente");
    }

    let portal = obrigatoria("MIXREMOTE_PORTAL", "https://portal.exemplo.invalid");
    let portal = portal.trim_end_matches('/');
    let local = |h: &str| h == "localhost" || h == "127.0.0.1";
    let aceito = match portal.split_once("://") {
        Some(("https", r)) => host_e_porta(r).is_some(),
        Some(("http", r)) => host_e_porta(r).map_or(false, local),
        _ => false,
    };
    if !aceito {
        falhar("MIXREMOTE_PORTAL deve ser https://endereco[:porta], sem caminho (http:// só para localhost)");
    }

    let hbbs = obrigatoria("MIXREMOTE_HBBS", "hbbs.exemplo.invalid").to_lowercase();
    match host_e_porta(&hbbs) {
        None => falhar("MIXREMOTE_HBBS deve ser endereco[:porta]"),
        Some(h) if h == "rustdesk.com" || h.ends_with(".rustdesk.com") => {
            falhar("MIXREMOTE_HBBS não pode ser um servidor público do RustDesk")
        }
        _ => {}
    }

    // Chave pública Ed25519 do hbbs (id_ed25519.pub): 32 bytes em base64.
    let chave = obrigatoria("MIXREMOTE_CHAVE_HBBS", "44 caracteres terminados em =");
    let corpo = chave.strip_suffix('=').unwrap_or_default();
    if corpo.len() != 43 || !corpo.chars().all(|c| c.is_ascii_alphanumeric() || "+/".contains(c)) {
        falhar("MIXREMOTE_CHAVE_HBBS deve ser a chave PÚBLICA do hbbs (arquivo id_ed25519.pub, 44 caracteres)");
    }

    // Exigido pela AGPL: quem recebe o programa precisa saber onde está o código.
    let codigo = obrigatoria("MIXREMOTE_CODIGO_FONTE", "https://github.com/exemplo/MixRemote-App");
    if !codigo.starts_with("https://") || codigo.contains(|c: char| c.is_whitespace() || c == '"') {
        falhar("MIXREMOTE_CODIGO_FONTE deve ser um link https://");
    }

    for (nome, valor) in [
        ("VARIANTE", variante.as_str()),
        ("PORTAL", portal),
        ("HBBS", &hbbs),
        ("CHAVE_HBBS", &chave),
        ("CODIGO_FONTE", &codigo),
    ] {
        println!("cargo:rustc-env=MIX_{nome}={valor}");
    }
}
