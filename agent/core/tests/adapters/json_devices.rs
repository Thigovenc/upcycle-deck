use super::*;

#[test]
fn saves_and_replaces_the_list() {
    let dir = std::env::temp_dir().join(format!("upcycle-test-{}-devices", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let repo = JsonDeviceRepository::new(dir.join("devices.json"));
    assert!(repo.load().unwrap().is_empty());
    let device = PairedDevice {
        id: "1".into(),
        name: "Phone".into(),
        key_hash: "abc".into(),
    };
    repo.save(std::slice::from_ref(&device)).unwrap();
    assert_eq!(repo.load().unwrap(), vec![device]);
    repo.save(&[]).unwrap();
    assert!(repo.load().unwrap().is_empty());
}
