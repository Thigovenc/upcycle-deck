use super::*;

#[test]
fn saves_and_removes_the_address() {
    let dir = std::env::temp_dir().join(format!("upcycle-test-{}-calendar", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let repo = JsonCalendarRepository::new(dir.join("calendar.json"));
    assert_eq!(repo.load().unwrap(), None);
    let address = CalendarAddress::new("https://example.com/me.ics").unwrap();
    repo.save(Some(&address)).unwrap();
    assert_eq!(repo.load().unwrap(), Some(address));
    repo.save(None).unwrap();
    assert_eq!(repo.load().unwrap(), None);
    assert!(
        !fs::read_to_string(dir.join("calendar.json"))
            .unwrap()
            .contains("example")
    );
    fs::remove_dir_all(&dir).unwrap();
}
