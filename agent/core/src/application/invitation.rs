use std::sync::Arc;

use serde::Serialize;

use crate::application::pairing::{CODE_LIFETIME, PairingService};

/// Makes what a new phone needs to pair, for the terminal and the window to show.
pub struct Inviter {
    pub pairing: Arc<PairingService>,
    /// Where the phone finds this agent now, e.g. `192.168.0.10:8765`.
    pub address: Box<dyn Fn() -> String + Send + Sync>,
    /// Phones can connect over Wi-Fi, not only over the USB cable.
    pub lan: bool,
    pub port: u16,
    pub fingerprint: String,
}

/// Works once, for a few minutes.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Invitation {
    /// What the QR code says.
    pub link: String,
    pub address: String,
    /// With a dash in the middle, easier to type.
    pub code: String,
    /// The phone shows the same one when the address was typed instead of scanned.
    pub fingerprint: String,
    /// Pairs a browser on this computer.
    pub browser_url: String,
    pub seconds: u64,
    pub lan: bool,
}

impl Inviter {
    pub fn invite(&self) -> anyhow::Result<Invitation> {
        let code = self.pairing.new_code()?;
        let address = (self.address)();
        Ok(Invitation {
            link: pairing_link(&address, &code, &self.fingerprint),
            address,
            code: format!("{}-{}", &code[..4], &code[4..]),
            fingerprint: self.fingerprint.clone(),
            browser_url: format!("https://127.0.0.1:{}/pair?code={code}", self.port),
            seconds: CODE_LIFETIME.as_secs(),
            lan: self.lan,
        })
    }
}

/// The app reads the same format in `PairingLink.kt`.
fn pairing_link(address: &str, code: &str, fingerprint: &str) -> String {
    let certificate: String = fingerprint.split_whitespace().collect();
    format!("upcycledeck://pair?address={address}&code={code}&cert={certificate}")
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use crate::application::pairing::tests::service;

    pub fn inviter() -> Inviter {
        Inviter {
            pairing: Arc::new(service()),
            address: Box::new(|| "192.168.0.10:8765".into()),
            lan: true,
            port: 8765,
            fingerprint: "AAAA BBBB\nCCCC DDDD".into(),
        }
    }

    #[test]
    fn writes_the_link_the_app_reads() {
        assert_eq!(
            pairing_link("192.168.0.10:8765", "ABCD2345", "AAAA BBBB\nCCCC DDDD"),
            "upcycledeck://pair?address=192.168.0.10:8765&code=ABCD2345&cert=AAAABBBBCCCCDDDD"
        );
    }

    #[test]
    fn invites_with_a_code_that_works() {
        let inviter = inviter();
        let invitation = inviter.invite().unwrap();
        let typed = invitation.code.replace('-', "");
        assert!(invitation.link.contains(&typed) && invitation.browser_url.ends_with(&typed));
        assert!(inviter.pairing.pair(&invitation.code, "Phone").is_ok());
    }
}
