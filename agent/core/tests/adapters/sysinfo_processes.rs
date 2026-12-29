use super::*;

#[test]
fn finds_itself_and_ends_a_program_it_started() {
    let mut control = SysinfoProcesses::new().unwrap();
    let (program, args) = if cfg!(windows) {
        ("ping", ["-n", "30", "127.0.0.1"])
    } else {
        ("tail", ["-n", "0", "-f"])
    };
    let mut child = std::process::Command::new(program)
        .args(args)
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::null())
        .spawn()
        .unwrap();
    let processes = control.list().unwrap();
    assert!(control.total_memory() > 0);
    let me = processes.iter().find(|p| p.pid == control.own_pid()).unwrap();
    assert!(!me.system && me.memory > 0);
    assert!(processes.iter().any(|p| p.pid == child.id()));

    control.end(child.id());
    assert!(!child.wait().unwrap().success());
}

#[test]
fn names_programs_without_exe() {
    assert_eq!(program_name("Code.EXE", None), "Code");
    assert_eq!(program_name("System", None), "System");
}

#[cfg(windows)]
#[test]
fn recognises_the_files_of_windows() {
    assert!(is_system_file(Path::new(r"C:\WINDOWS\explorer.exe")));
    assert!(!is_system_file(Path::new(r"C:\Windows Games\game.exe")));
    assert!(!is_system_file(Path::new(
        r"C:\Program Files\Mozilla Firefox\firefox.exe"
    )));
}
