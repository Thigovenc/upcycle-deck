use std::fs;
use std::io::Write;
use std::path::Path;
use std::sync::Arc;

use anyhow::Context;
use aws_lc_rs::digest::{SHA256, digest};
use rcgen::{CertificateParams, DnType, KeyPair, PKCS_ECDSA_P256_SHA256};
use rustls::ServerConfig;
use rustls::pki_types::pem::PemObject;
use rustls::pki_types::{CertificateDer, PrivateKeyDer};

/// The certificate this agent signs for itself, and its private key.
///
/// The phone accepts only the certificate the person confirmed, so it must survive restarts.
/// Both parts live in one file: they are useless apart and can never get out of step.
pub struct TlsIdentity {
    certificate: CertificateDer<'static>,
    key: PrivateKeyDer<'static>,
}

impl TlsIdentity {
    /// Reads the identity, or creates it on first start. A damaged file is an error, not a reason to
    /// create another one: a new certificate looks like an attack to every phone that trusts this agent.
    pub fn load_or_create(path: &Path) -> anyhow::Result<Self> {
        if !path.exists() {
            create(path).with_context(|| format!("could not create {}", path.display()))?;
            tracing::info!(path = %path.display(), "created the TLS certificate");
        }
        let pem = fs::read(path).with_context(|| format!("could not read {}", path.display()))?;
        let damaged = || format!("{} is damaged; delete it to create a new certificate", path.display());
        Ok(Self {
            certificate: CertificateDer::from_pem_slice(&pem).with_context(damaged)?,
            key: PrivateKeyDer::from_pem_slice(&pem).with_context(damaged)?,
        })
    }

    /// What the person compares with the phone.
    pub fn fingerprint(&self) -> String {
        fingerprint(&self.certificate)
    }

    pub fn certificate(&self) -> &CertificateDer<'static> {
        &self.certificate
    }

    pub fn server_config(&self) -> anyhow::Result<ServerConfig> {
        let provider = Arc::new(rustls::crypto::aws_lc_rs::default_provider());
        let mut config = ServerConfig::builder_with_provider(provider)
            .with_safe_default_protocol_versions()?
            .with_no_client_auth()
            .with_single_cert(vec![self.certificate.clone()], self.key.clone_key())?;
        // WebSockets need HTTP/1.1.
        config.alpn_protocols = vec![b"http/1.1".to_vec()];
        Ok(config)
    }
}

fn create(path: &Path) -> anyhow::Result<()> {
    let mut params = CertificateParams::new(vec!["localhost".to_string(), "127.0.0.1".to_string()])?;
    params.distinguished_name.push(DnType::CommonName, "Upcycle Deck");
    // P-256: every Android version the app supports can use it.
    let key = KeyPair::generate_for(&PKCS_ECDSA_P256_SHA256)?;
    let certificate = params.self_signed(&key)?;

    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let mut options = fs::OpenOptions::new();
    options.write(true).create_new(true);
    // On Windows the user's profile folder is already private.
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    let mut file = options.open(path)?;
    file.write_all(format!("{}{}", certificate.pem(), key.serialize_pem()).as_bytes())?;
    Ok(())
}

/// SHA-256 as four lines of four groups. The Android app writes it the same way.
fn fingerprint(certificate: &[u8]) -> String {
    let hash = digest(&SHA256, certificate);
    let groups: Vec<String> = hash
        .as_ref()
        .chunks(2)
        .map(|pair| format!("{:02X}{:02X}", pair[0], pair[1]))
        .collect();
    groups
        .chunks(4)
        .map(|line| line.join(" "))
        .collect::<Vec<_>>()
        .join("\n")
}

#[cfg(test)]
#[path = "../../tests/adapters/tls_identity.rs"]
mod tests;
