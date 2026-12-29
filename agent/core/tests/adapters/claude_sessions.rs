use serde_json::json;

use super::*;

#[test]
fn lists_only_the_open_sessions() {
    let folder = std::env::temp_dir().join(format!("upcycle-sessions-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis() as u64;
    let me = std::process::id();
    let write = |file: &str, content: String| std::fs::write(folder.join(file), content).unwrap();
    let file = |pid: u32, name: &str, status: &str, at: u64| {
        json!({ "pid": pid, "name": name, "cwd": r"C:\code\my-app", "status": status, "startedAt": at, "updatedAt": at, "statusUpdatedAt": at }).to_string()
    };
    write("1.json", file(me, "Fix the login", "busy", now));
    write("2.json", file(me, "", "waiting", now));
    write("3.json", file(me, "Its number went to another program", "busy", 1000));
    write("4.json", file(u32::MAX - 3, "Closed", "busy", now));
    write("5.json", "{ half a fi".into());
    write("1.key", file(me, "Not a session", "busy", now));

    let read = ClaudeSessions::in_folder(Some(folder.clone()))
        .unwrap()
        .sample()
        .unwrap();
    std::fs::remove_dir_all(&folder).unwrap();
    let found: Vec<_> = read.sessions.iter().map(|s| (s.name.as_str(), s.state)).collect();
    assert_eq!(
        found,
        [("my-app", SessionState::Waiting), ("Fix the login", SessionState::Busy)]
    );
    assert!(read.sessions[0].seconds < 60);
}

#[test]
fn no_folder_means_no_sessions() {
    for folder in [None, Some(PathBuf::from("does/not/exist"))] {
        let read = ClaudeSessions::in_folder(folder).unwrap().sample().unwrap();
        assert_eq!(read.sessions, []);
    }
}
