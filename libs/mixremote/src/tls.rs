//! Certificados do sistema mais os da Mozilla: o Windows só baixa certas raízes quando o Edge as usa.
//! Não há opção para aceitar certificado inválido.
use anyhow::Result;
use rustls::{ClientConfig, RootCertStore};
use std::sync::Arc;

pub(crate) fn configuracao() -> Result<ClientConfig> {
    let mut raizes = RootCertStore { roots: webpki_roots::TLS_SERVER_ROOTS.to_vec() };
    raizes.add_parsable_certificates(rustls_native_certs::load_native_certs().certs);
    Ok(ClientConfig::builder_with_provider(Arc::new(rustls::crypto::ring::default_provider()))
        .with_safe_default_protocol_versions()?
        .with_root_certificates(raizes)
        .with_no_client_auth())
}
