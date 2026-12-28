use std::time::Duration;

use mdns_sd::{IfKind, ServiceDaemon, ServiceInfo};

const SERVICE_TYPE: &str = "_upcycledeck._tcp.local.";

/// Tells the local network where this agent is (mDNS), so a paired phone finds it again when the
/// computer's address changes. It proves nothing: the phone still checks the certificate.
pub struct Announcement {
    daemon: ServiceDaemon,
    service: String,
}

impl Announcement {
    pub fn start(fingerprint: &str, port: u16) -> anyhow::Result<Self> {
        let daemon = ServiceDaemon::new()?;
        // The server only listens on IPv4.
        daemon.disable_interface(vec![IfKind::IPv6, IfKind::LoopbackV4])?;
        let name = service_name(fingerprint);
        let host = format!("{}.local.", name.replace(' ', "-").to_lowercase());
        // Follows the computer's addresses as they change.
        let info = ServiceInfo::new(SERVICE_TYPE, &name, &host, "", port, None)?.enable_addr_auto();
        let service = info.get_fullname().to_string();
        daemon.register(info)?;
        Ok(Self { daemon, service })
    }
}

impl Drop for Announcement {
    /// Says goodbye, so phones don't keep an address that no longer answers.
    fn drop(&mut self) {
        if let Ok(done) = self.daemon.unregister(&self.service) {
            let _ = done.recv_timeout(Duration::from_millis(500));
        }
        let _ = self.daemon.shutdown();
    }
}

/// The start of the fingerprint tells agents on the same network apart.
/// The app looks for the same name in `AgentFinder.kt`.
fn service_name(fingerprint: &str) -> String {
    let digits: String = fingerprint.split_whitespace().collect();
    format!("Upcycle Deck {}", &digits[..8])
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The Android app has the same test: both sides must use the same name.
    #[test]
    fn is_named_after_the_certificate() {
        assert_eq!(service_name("BA78 16BF 8F01 CFEA\n4141 40DE"), "Upcycle Deck BA7816BF");
    }
}
