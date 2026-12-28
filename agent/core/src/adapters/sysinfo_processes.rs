use std::path::Path;

use anyhow::anyhow;
use sysinfo::{MemoryRefreshKind, Pid, ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind};

use crate::domain::processes::Process;
use crate::ports::ProcessControl;

/// The processes of this computer, from the `sysinfo` crate.
pub struct SysinfoProcesses {
    system: System,
    own_pid: u32,
    /// `sysinfo` counts one busy core as 100%.
    cores: f32,
}

impl SysinfoProcesses {
    pub fn new() -> anyhow::Result<Self> {
        let mut system = System::new().map_err(|e| anyhow!("could not open system information: {e:?}"))?;
        system.refresh_memory_specifics(MemoryRefreshKind::nothing().with_ram());
        Ok(Self {
            system,
            own_pid: std::process::id(),
            cores: std::thread::available_parallelism().map_or(1.0, |n| n.get() as f32),
        })
    }
}

impl ProcessControl for SysinfoProcesses {
    fn list(&mut self) -> anyhow::Result<Vec<Process>> {
        let what = ProcessRefreshKind::nothing()
            .with_cpu()
            .with_memory()
            .with_exe(UpdateKind::OnlyIfNotSet)
            .with_user(UpdateKind::OnlyIfNotSet);
        self.system
            .refresh_processes_specifics(ProcessesToUpdate::All, true, what);
        let me = self
            .system
            .process(Pid::from_u32(self.own_pid))
            .and_then(|p| p.user_id());
        let processes = self.system.processes().values();
        Ok(processes
            // On Windows, process 0 stands for the time the processor is idle.
            .filter(|p| p.pid().as_u32() != 0)
            .map(|p| Process {
                pid: p.pid().as_u32(),
                parent: p.parent().map(Pid::as_u32),
                name: program_name(&p.name().to_string_lossy(), p.exe()),
                usage: p.cpu_usage() / self.cores,
                memory: p.memory(),
                system: p.user_id().is_none() || p.user_id() != me || p.exe().is_none_or(is_system_file),
            })
            .collect())
    }

    fn end(&mut self, pid: u32) {
        if let Some(process) = self.system.process(Pid::from_u32(pid)) {
            process.kill();
        }
    }

    fn total_memory(&self) -> u64 {
        self.system.total_memory()
    }

    fn own_pid(&self) -> u32 {
        self.own_pid
    }
}

/// Linux cuts the names of processes at 15 letters, so there the file tells it better.
fn program_name(process: &str, exe: Option<&Path>) -> String {
    let file = exe.and_then(Path::file_name).map(|f| f.to_string_lossy());
    let name = match &file {
        Some(file) if cfg!(unix) => file.trim_end_matches(" (deleted)"),
        _ => process,
    };
    let is_exe = name.len() > 4 && name.to_ascii_lowercase().ends_with(".exe");
    if is_exe { &name[..name.len() - 4] } else { name }.to_string()
}

#[cfg(windows)]
fn is_system_file(exe: &Path) -> bool {
    let windows = std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into());
    let folder = format!(r"{}\", windows.trim_end_matches('\\').to_lowercase());
    exe.to_string_lossy().to_lowercase().starts_with(&folder)
}

#[cfg(not(windows))]
fn is_system_file(exe: &Path) -> bool {
    ["/System", "/usr/lib/systemd", "/lib/systemd", "/usr/libexec"]
        .iter()
        .any(|folder| exe.starts_with(folder))
}

#[cfg(test)]
mod tests {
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
}
