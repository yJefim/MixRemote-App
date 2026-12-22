//! Modelo e uso de processador, memória e discos. Só lê; não precisa de administrador e não abre outro programa.
#[cfg(windows)]
mod windows;
#[cfg(windows)]
pub use crate::windows::Coletor;
#[cfg(windows)]
pub mod servicos;

/// Parar um destes derruba o Windows, a rede, a proteção ou o próprio acesso remoto. Não param nem por engano,
/// nem por serem parte de outro pedido.
#[cfg_attr(not(windows), allow(dead_code))]
fn essencial(servico: &str) -> bool {
    const LISTA: &[&str] = &[
        "mixremotecliente", // o acesso remoto
        "rpcss", "rpceptmapper", "dcomlaunch", "lsm", "samss", "eventlog", "plugplay", "power", "profsvc", "schedule", "gpsvc", // Windows
        "brokerinfrastructure", "systemeventsbroker", "coremessagingregistrar", "staterepository", "usermanager", "winmgmt",
        "cryptsvc", "trustedinstaller", "keyiso", "vaultsvc", "netlogon", "ntds", "kdc",
        "bfe", "mpssvc", "windefend", "wdnissvc", "sense", "wscsvc", "securityhealthservice", "mdcoresvc", // proteção
        "dhcp", "dnscache", "nsi", "nlasvc", "netprofm", "wcmsvc", "wlansvc", "lanmanworkstation", // rede
    ];
    // Serviços por usuário têm um sufixo, como "CDPUserSvc_3a1f2".
    LISTA.contains(&servico.to_lowercase().as_str())
}

/// Pentes de memória, da tabela SMBIOS que o fabricante grava na placa-mãe (registros do tipo 17).
#[cfg_attr(not(windows), allow(dead_code))]
fn pentes(tabela: &[u8]) -> Vec<serde_json::Value> {
    let mut lista = Vec::new();
    let mut i = 0;
    while let (Some(&tipo), Some(&tamanho)) = (tabela.get(i), tabela.get(i + 1)) {
        let fim = i + tamanho as usize;
        let Some(r) = tabela.get(i..fim).filter(|r| r.len() >= 4) else { break };
        // Depois da parte fixa vêm os textos, cada um terminado em zero, e mais um zero no fim.
        let mut proximo = fim;
        while tabela.get(proximo..proximo + 2).is_some_and(|x| x != [0, 0]) {
            proximo += 1;
        }
        let textos: Vec<&[u8]> = tabela.get(fim..proximo).unwrap_or_default().split(|b| *b == 0).collect();
        let byte = |o: usize| r.get(o).copied().unwrap_or(0);
        let palavra = |o: usize| u16::from_le_bytes([byte(o), byte(o + 1)]);
        let texto = |o: usize| {
            let t = (byte(o) as usize).checked_sub(1).and_then(|n| textos.get(n)).copied().unwrap_or_default();
            let t = String::from_utf8_lossy(t).trim().to_owned();
            let vazio = ["unknown", "undefined", "not specified", "none"].contains(&t.to_lowercase().as_str())
                || t.starts_with("0x")
                || t.chars().all(|c| c == '0');
            if vazio { String::new() } else { t }
        };
        if tipo == 127 {
            break;
        }
        if tipo == 17 {
            let megas = match palavra(0x0C) {
                0 | 0xFFFF => 0,
                0x7FFF => u32::from_le_bytes([byte(0x1C), byte(0x1D), byte(0x1E), byte(0x1F)]) as u64,
                n if n & 0x8000 != 0 => (n & 0x7FFF) as u64 / 1024,
                n => n as u64,
            };
            if megas > 0 {
                let geracao = match byte(0x12) {
                    0x18 => "DDR3",
                    0x1A => "DDR4",
                    0x1D => "LPDDR3",
                    0x1E => "LPDDR4",
                    0x22 => "DDR5",
                    0x23 => "LPDDR5",
                    _ => "",
                };
                let mhz = match palavra(0x20) {
                    0 | 0xFFFF => palavra(0x15),
                    n => n,
                };
                lista.push(serde_json::json!({
                    "modelo": format!("{} {}", texto(0x17), texto(0x1A)).trim(),
                    "tamanho": megas * 1024 * 1024,
                    "tipo": geracao,
                    "mhz": if mhz == 0xFFFF { 0 } else { mhz },
                }));
            }
        }
        i = proximo + 2;
    }
    lista
}

#[cfg(test)]
mod testes {
    use super::pentes;

    fn registro(tipo: u8, campos: &[(usize, u8)], textos: &str) -> Vec<u8> {
        let mut r = vec![0; 0x28];
        r[0] = tipo;
        r[1] = 0x28;
        for (o, b) in campos {
            r[*o] = *b;
        }
        r.extend(textos.bytes());
        r.extend(if textos.is_empty() { &[0, 0][..] } else { &[0][..] });
        r
    }

    #[test]
    fn le_os_pentes_e_pula_o_resto() {
        let mut t = registro(1, &[], "Placa\0");
        // 8 GB, DDR4, 2666 MHz.
        t.extend(registro(17, &[(0x0D, 0x20), (0x12, 0x1A), (0x15, 0x6A), (0x16, 0x0A), (0x17, 1), (0x1A, 2)], "Kingston\0KF426C16BB/8  \0"));
        t.extend(registro(17, &[], "")); // vazio
        // 32 GB pelo campo estendido, sem fabricante.
        t.extend(registro(17, &[(0x0C, 0xFF), (0x0D, 0x7F), (0x1D, 0x80), (0x12, 0x22), (0x17, 1)], "Unknown\0"));
        t.extend(registro(127, &[], ""));
        let p = pentes(&t);
        assert_eq!(p.len(), 2);
        assert_eq!(p[0]["modelo"], "Kingston KF426C16BB/8");
        assert_eq!(p[0]["tamanho"], 8u64 << 30);
        assert_eq!(p[0]["tipo"], "DDR4");
        assert_eq!(p[0]["mhz"], 2666);
        assert_eq!(p[1]["modelo"], "");
        assert_eq!(p[1]["tamanho"], 32u64 << 30);
    }

    #[test]
    fn tabela_cortada_nao_derruba() {
        let t = registro(17, &[(0x0D, 0x20), (0x17, 9)], "A\0");
        for n in 0..t.len() {
            pentes(&t[..n]);
        }
        assert!(pentes(&[17, 0, 0, 0, 0, 0]).is_empty());
    }

    #[test]
    fn essenciais_sem_olhar_maiusculas() {
        for s in ["RpcSs", "WinDefend", "MixRemoteCliente", "Dhcp"] {
            assert!(super::essencial(s), "{s}");
        }
        for s in ["Spooler", "MSSQLSERVER", "W32Time", ""] {
            assert!(!super::essencial(s), "{s}");
        }
    }

    #[cfg(windows)]
    #[test]
    fn servicos_neste_computador() {
        use super::servicos::{listar, mudar, Acao};
        let achar = |nome: &str| listar().unwrap().into_iter().find(|s| s["nome"] == nome);
        let todos = listar().unwrap();
        println!("{} serviços; {} e {}", todos.len(), achar("Spooler").unwrap(), achar("RpcSs").unwrap());
        assert!(todos.len() > 50);
        assert_eq!(achar("RpcSs").unwrap()["essencial"], true);
        println!("iniciar: {:?}", mudar("Spooler", Acao::Iniciar));
        assert_eq!(achar("Spooler").unwrap()["estado"], "ligado");
        println!("reiniciar: {:?}", mudar("Spooler", Acao::Reiniciar).unwrap());
        assert_eq!(achar("Spooler").unwrap()["estado"], "ligado");
        mudar("Spooler", Acao::Parar).unwrap();
        assert_eq!(achar("Spooler").unwrap()["estado"], "parado");
        for s in ["RpcSs", "rpcss", "WinDefend", "EventLog"] {
            println!("{s}: {}", mudar(s, Acao::Parar).unwrap_err());
        }
        assert_eq!(achar("EventLog").unwrap()["estado"], "ligado");
        println!("inexistente: {}", mudar("NaoExiste \" & calc", Acao::Iniciar).unwrap_err());
    }

    #[cfg(windows)]
    #[test]
    fn coleta_neste_computador() {
        let mut c = super::Coletor::default();
        c.coletar();
        std::thread::sleep(std::time::Duration::from_millis(600));
        let v = c.coletar();
        println!("{}", serde_json::to_string_pretty(&v).unwrap());
        assert!(!v["cpu"]["modelo"].as_str().unwrap().is_empty());
        assert!((0..=100).contains(&v["cpu"]["uso"].as_i64().unwrap()));
        assert!(v["memoria"]["usada"].as_u64().unwrap() < v["memoria"]["total"].as_u64().unwrap());
        let volumes: Vec<_> = v["discos"].as_array().unwrap().iter().flat_map(|d| d["volumes"].as_array().unwrap()).collect();
        assert!(volumes.iter().any(|x| x["letra"] == "C" && x["total"].as_u64().unwrap() > 0));
        assert!(v["discos"][0]["tamanho"].as_u64().unwrap() > 0);
    }
}
