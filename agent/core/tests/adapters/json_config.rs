use super::*;

fn temp_file(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("upcycle-test-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    dir.join("config.json")
}

#[test]
fn writes_and_reads_the_default_config() {
    let path = temp_file("default");
    let repo = JsonConfigRepository::new(&path);
    let first = repo.load().unwrap();
    assert!(path.exists());
    assert_eq!(repo.load().unwrap(), first);

    let mut changed = first;
    changed.theme = "modern".into();
    repo.save(&changed).unwrap();
    assert_eq!(repo.load().unwrap(), changed);
}

#[test]
fn rejects_an_invalid_config() {
    let path = temp_file("invalid");
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(&path, r#"{"layout":{"grid":{"columns":4,"rows":2},"pages":[]}}"#).unwrap();
    let err = JsonConfigRepository::new(&path).load().unwrap_err();
    assert!(format!("{err:#}").contains("at least one page"));
}
