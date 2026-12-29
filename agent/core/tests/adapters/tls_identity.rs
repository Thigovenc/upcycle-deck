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
