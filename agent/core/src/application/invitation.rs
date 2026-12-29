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
#[path = "../../tests/application/invitation.rs"]
pub mod tests;
