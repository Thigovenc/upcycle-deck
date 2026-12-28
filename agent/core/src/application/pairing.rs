use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use anyhow::anyhow;
use aws_lc_rs::digest::{SHA256, digest};
use aws_lc_rs::rand;
use thiserror::Error;

use crate::domain::device::{PairedDevice, clean_name};
use crate::ports::DeviceRepository;

pub const CODE_LIFETIME: Duration = Duration::from_secs(5 * 60);
const MAX_ATTEMPTS: u8 = 5;
/// 32 symbols without the look-alikes I, O, 0 and 1, so five bits of a random byte pick one evenly.
const ALPHABET: &[u8; 32] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";

/// Use case: decide which devices may talk to this agent.
///
/// The person asks for a code on the PC. Whoever presents it in time gets a key of their own,
/// and the code stops working. Everything else on the network is refused.
pub struct PairingService {
    repo: Arc<dyn DeviceRepository>,
    state: Mutex<State>,
}

struct State {
    devices: Vec<PairedDevice>,
    offer: Option<Offer>,
}

struct Offer {
    code: String,
    expires: Instant,
    attempts_left: u8,
}

#[derive(Debug, Error)]
pub enum PairError {
    #[error("This code is wrong, was already used or has expired. Ask for a new one on the PC.")]
    Refused,
    #[error("The PC could not save the pairing.")]
    Failed(#[source] anyhow::Error),
}

impl PairingService {
    pub fn new(repo: Arc<dyn DeviceRepository>) -> anyhow::Result<Self> {
        let devices = repo.load()?;
        Ok(Self {
            repo,
            state: Mutex::new(State { devices, offer: None }),
        })
    }

    /// Creates a code for one device. It replaces the previous one.
    pub fn new_code(&self) -> anyhow::Result<String> {
        let code: String = random::<8>()?
            .iter()
            .map(|b| ALPHABET[usize::from(b & 31)] as char)
            .collect();
        self.state.lock().unwrap().offer = Some(Offer {
            code: code.clone(),
            expires: Instant::now() + CODE_LIFETIME,
            attempts_left: MAX_ATTEMPTS,
        });
        Ok(code)
    }

    /// Takes back a code nobody used.
    pub fn cancel_code(&self) {
        self.state.lock().unwrap().offer = None;
    }

    /// Exchanges the code for the device's key.
    pub fn pair(&self, code: &str, name: &str) -> Result<String, PairError> {
        self.pair_at(code, name, Instant::now())
    }

    fn pair_at(&self, code: &str, name: &str, now: Instant) -> Result<String, PairError> {
        let mut state = self.state.lock().unwrap();
        let offer = state.offer.as_mut().ok_or(PairError::Refused)?;
        if now >= offer.expires || offer.attempts_left == 0 {
            state.offer = None;
            return Err(PairError::Refused);
        }
        if normalize(code) != offer.code {
            offer.attempts_left -= 1;
            return Err(PairError::Refused);
        }

        let key = hex(&random::<32>().map_err(PairError::Failed)?);
        let device = PairedDevice {
            id: hex(&random::<8>().map_err(PairError::Failed)?),
            name: clean_name(name),
            key_hash: hash(&key),
        };
        let mut devices = state.devices.clone();
        devices.push(device);
        self.repo.save(&devices).map_err(PairError::Failed)?;
        state.devices = devices;
        state.offer = None;
        Ok(key)
    }

    /// The id of the device this key belongs to.
    pub fn authorize(&self, key: &str) -> Option<String> {
        let hash = hash(key);
        let state = self.state.lock().unwrap();
        state.devices.iter().find(|d| d.key_hash == hash).map(|d| d.id.clone())
    }

    /// Open connections ask this again and again, so forgetting a device also cuts it off.
    pub fn is_paired(&self, id: &str) -> bool {
        self.state.lock().unwrap().devices.iter().any(|d| d.id == id)
    }

    pub fn devices(&self) -> Vec<PairedDevice> {
        self.state.lock().unwrap().devices.clone()
    }

    /// Removes a device. Returns it, or `None` when there is no such id.
    pub fn forget(&self, id: &str) -> anyhow::Result<Option<PairedDevice>> {
        let mut state = self.state.lock().unwrap();
        let mut devices = state.devices.clone();
        let Some(index) = devices.iter().position(|d| d.id == id) else {
            return Ok(None);
        };
        let removed = devices.remove(index);
        self.repo.save(&devices)?;
        state.devices = devices;
        Ok(Some(removed))
    }
}

/// People may type the code in lower case or with the dash it is shown with.
fn normalize(code: &str) -> String {
    code.chars()
        .filter(char::is_ascii_alphanumeric)
        .map(|c| c.to_ascii_uppercase())
        .collect()
}

fn random<const N: usize>() -> anyhow::Result<[u8; N]> {
    let mut bytes = [0; N];
    rand::fill(&mut bytes).map_err(|_| anyhow!("the system has no secure random numbers"))?;
    Ok(bytes)
}

fn hash(key: &str) -> String {
    hex(digest(&SHA256, key.as_bytes()).as_ref())
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    #[derive(Default)]
    pub struct MemoryDevices {
        pub saved: Mutex<Vec<PairedDevice>>,
        pub broken: bool,
    }

    impl DeviceRepository for MemoryDevices {
        fn load(&self) -> anyhow::Result<Vec<PairedDevice>> {
            Ok(self.saved.lock().unwrap().clone())
        }

        fn save(&self, devices: &[PairedDevice]) -> anyhow::Result<()> {
            if self.broken {
                return Err(anyhow!("disk full"));
            }
            *self.saved.lock().unwrap() = devices.to_vec();
            Ok(())
        }
    }

    pub fn service() -> PairingService {
        PairingService::new(Arc::new(MemoryDevices::default())).unwrap()
    }

    #[test]
    fn a_code_pairs_exactly_one_device() {
        let service = service();
        let code = service.new_code().unwrap();
        let key = service.pair(&code, "Moto G").unwrap();
        assert_eq!(service.devices()[0].name, "Moto G");
        assert_eq!(service.authorize(&key), Some(service.devices()[0].id.clone()));
        assert!(matches!(service.pair(&code, "Other"), Err(PairError::Refused)));
        assert_eq!(service.devices().len(), 1);
    }

    #[test]
    fn accepts_the_code_as_people_type_it() {
        let service = service();
        let code = service.new_code().unwrap().to_lowercase();
        assert!(
            service
                .pair(&format!(" {}-{} ", &code[..4], &code[4..]), "Phone")
                .is_ok()
        );
    }

    #[test]
    fn refuses_without_an_offer_and_after_it_expires() {
        let service = service();
        assert!(matches!(service.pair("", "Phone"), Err(PairError::Refused)));
        let code = service.new_code().unwrap();
        let late = Instant::now() + CODE_LIFETIME;
        assert!(matches!(service.pair_at(&code, "Phone", late), Err(PairError::Refused)));
    }

    #[test]
    fn stops_accepting_a_code_after_too_many_guesses() {
        let service = service();
        let code = service.new_code().unwrap();
        for _ in 0..MAX_ATTEMPTS {
            assert!(service.pair("WRONG", "Phone").is_err());
        }
        assert!(matches!(service.pair(&code, "Phone"), Err(PairError::Refused)));
    }

    #[test]
    fn forgets_devices() {
        let service = service();
        let code = service.new_code().unwrap();
        let key = service.pair(&code, "Phone").unwrap();
        let id = service.authorize(&key).unwrap();
        assert!(service.is_paired(&id));
        assert_eq!(service.forget(&id).unwrap().unwrap().name, "Phone");
        assert!(!service.is_paired(&id));
        assert_eq!(service.authorize(&key), None);
        assert_eq!(service.forget(&id).unwrap(), None);
    }

    #[test]
    fn remembers_devices_but_never_stores_the_key() {
        let repo = Arc::new(MemoryDevices::default());
        let service = PairingService::new(repo.clone()).unwrap();
        let key = service.pair(&service.new_code().unwrap(), "Phone").unwrap();
        assert!(!format!("{:?}", repo.saved.lock().unwrap()).contains(&key));
        assert!(PairingService::new(repo).unwrap().authorize(&key).is_some());
    }

    #[test]
    fn does_not_pair_when_saving_fails() {
        let repo = Arc::new(MemoryDevices {
            broken: true,
            ..Default::default()
        });
        let service = PairingService::new(repo).unwrap();
        let code = service.new_code().unwrap();
        assert!(matches!(service.pair(&code, "Phone"), Err(PairError::Failed(_))));
        assert!(service.devices().is_empty());
    }
}
