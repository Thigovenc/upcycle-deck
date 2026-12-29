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
