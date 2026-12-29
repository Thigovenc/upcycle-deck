use super::*;

#[test]
fn saves_the_list() {
    let dir = std::env::temp_dir().join(format!("upcycle-test-{}-tasks", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let repo = JsonTaskRepository::new(dir.join("tasks.json"));
    let mut list = repo.load().unwrap();
    assert_eq!(list, TaskList::default());
    for text in ["Comprar café", "Call the bank"] {
        list.add(text).unwrap();
        repo.save(&list).unwrap();
        assert_eq!(repo.load().unwrap(), list);
    }
    assert_eq!(fs::read_dir(&dir).unwrap().count(), 1);
    fs::write(dir.join("tasks.json"), "{").unwrap();
    assert!(repo.load().is_err());
}
