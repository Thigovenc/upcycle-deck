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
mod tests {
    use std::path::PathBuf;

    use super::*;

    fn temp_file(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("upcycle-test-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        dir.join("identity.pem")
    }

    /// The Android app has the same test: both sides must print the same text.
    #[test]
    fn fingerprint_matches_the_text_the_phone_shows() {
        assert_eq!(
            fingerprint(b"abc"),
            "BA78 16BF 8F01 CFEA\n4141 40DE 5DAE 2223\nB003 61A3 9617 7A9C\nB410 FF61 F200 15AD"
        );
    }

    #[test]
    fn keeps_the_same_certificate_across_restarts() {
        let path = temp_file("identity-same");
        let first = TlsIdentity::load_or_create(&path).unwrap();
        let second = TlsIdentity::load_or_create(&path).unwrap();
        assert_eq!(first.fingerprint(), second.fingerprint());
        second.server_config().unwrap();
    }

    #[test]
    fn never_replaces_a_damaged_identity() {
        let path = temp_file("identity-damaged");
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, "not a certificate").unwrap();
        let err = TlsIdentity::load_or_create(&path).err().unwrap();
        assert!(format!("{err:#}").contains("is damaged"));
        assert_eq!(fs::read_to_string(&path).unwrap(), "not a certificate");
    }

    #[cfg(unix)]
    #[test]
    fn only_the_owner_can_read_the_private_key() {
        use std::os::unix::fs::PermissionsExt;
        let path = temp_file("identity-mode");
        TlsIdentity::load_or_create(&path).unwrap();
        assert_eq!(fs::metadata(&path).unwrap().permissions().mode() & 0o777, 0o600);
    }
}
