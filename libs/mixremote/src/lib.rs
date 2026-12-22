//! Tudo o que o MixRemote acrescenta ao RustDesk e não depende dele.
//! A ponte com o RustDesk fica em `src/mixremote.rs`, na raiz do projeto.
pub mod acesso;
pub mod agente;
pub mod bilhete;
pub mod endereco;
pub mod identidade;
pub mod protocolo;
pub mod senha;
pub mod sistema;
pub mod termo;
mod tls;

pub use zeroize::{Zeroize, Zeroizing};

pub const PORTAL: &str = env!("MIX_PORTAL");
pub const HBBS: &str = env!("MIX_HBBS");
pub const CHAVE_HBBS: &str = env!("MIX_CHAVE_HBBS");
pub const CODIGO_FONTE: &str = env!("MIX_CODIGO_FONTE");
pub const VARIANTE: &str = env!("MIX_VARIANTE");

/// `c` de cliente, `t` de técnico: a primeira letra basta para decidir em tempo de compilação.
pub const CLIENTE: bool = VARIANTE.as_bytes()[0] == b'c';
pub const TECNICO: bool = !CLIENTE;

/// Nome interno: pasta, serviço, registro e canais de comunicação. Sem espaço nem acento.
pub const NOME_INTERNO: &str = if CLIENTE { "MixRemoteCliente" } else { "MixRemoteTecnico" };
/// Nome mostrado às pessoas.
pub const NOME: &str = if CLIENTE { "MixRemote Cliente" } else { "MixRemote Técnico" };
/// Tipo de link registrado no Windows. O do cliente existe só para não disputar o do técnico.
pub const TIPO_DE_LINK: &str = if CLIENTE { "mixremotecliente" } else { "mixremote" };
