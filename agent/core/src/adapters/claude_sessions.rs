//! The open sessions of Claude Code, from the small files it keeps for each one in `~/.claude/sessions`.
//! They hold the name and the state, not the conversation, which this agent never opens.
//!
//! The supported way is `claude agents --json`, but it starts a whole program for each reading, and who
//! only has the desktop app doesn't have the command. As the files can change with any version, one that
//! doesn't look as expected is left out.

use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::anyhow;
use serde::Deserialize;
use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, System};

use crate::domain::ai::{AiSession, AiSessions, SessionState};
use crate::ports::StatsSource;

pub struct ClaudeSessions {
    folder: Option<PathBuf>,
    system: System,
}

/// Times are in milliseconds since 1970.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SessionFile {
    pid: u32,
    #[serde(default)]
    name: String,
    #[serde(default)]
    cwd: String,
    status: String,
    started_at: u64,
    updated_at: Option<u64>,
    status_updated_at: Option<u64>,
}

impl ClaudeSessions {
    pub fn new() -> anyhow::Result<Self> {
        let folder = std::env::var_os("CLAUDE_CONFIG_DIR")
            .map(PathBuf::from)
            .or_else(|| dirs::home_dir().map(|home| home.join(".claude")));
        Self::in_folder(folder.map(|f| f.join("sessions")))
    }

    fn in_folder(folder: Option<PathBuf>) -> anyhow::Result<Self> {
        let system = System::new().map_err(|e| anyhow!("could not open system information: {e:?}"))?;
        Ok(Self { folder, system })
    }

    /// A session that was closed by force leaves its file behind, and its number can go to another
    /// program, which then started after the file was last written.
    fn is_open(&mut self, file: &SessionFile) -> bool {
        let pid = Pid::from_u32(file.pid);
        self.system
            .refresh_processes_specifics(ProcessesToUpdate::Some(&[pid]), true, ProcessRefreshKind::nothing());
        let written = file.updated_at.unwrap_or(file.started_at) / 1000;
        self.system.process(pid).is_some_and(|p| p.start_time() <= written + 1)
    }
}

impl StatsSource for ClaudeSessions {
    type Reading = AiSessions;

    fn sample(&mut self) -> anyhow::Result<AiSessions> {
        let now = SystemTime::now().duration_since(UNIX_EPOCH)?.as_millis() as u64;
        // Without Claude Code there is no folder, and so no sessions.
        let files = self.folder.as_deref().map(read_files).unwrap_or_default();
        let open = files.into_iter().filter(|file| self.is_open(file));
        Ok(AiSessions::new(open.map(|file| session(file, now)).collect()))
    }
}

fn read_files(folder: &Path) -> Vec<SessionFile> {
    let entries = std::fs::read_dir(folder).into_iter().flatten().flatten();
    entries
        .map(|entry| entry.path())
        // The folder also has keys, which are none of our business.
        .filter(|path| path.extension().is_some_and(|e| e == "json"))
        .filter_map(|path| serde_json::from_slice(&std::fs::read(path).ok()?).ok())
        .collect()
}

fn session(file: SessionFile, now: u64) -> AiSession {
    let folder = file.cwd.rsplit(['/', '\\']).find(|part| !part.is_empty());
    let name = match file.name.trim() {
        "" => folder.unwrap_or("Session"),
        name => name,
    };
    AiSession {
        name: name.to_string(),
        state: match file.status.as_str() {
            "waiting" => SessionState::Waiting,
            "busy" => SessionState::Busy,
            _ => SessionState::Idle,
        },
        seconds: now.saturating_sub(file.status_updated_at.unwrap_or(file.started_at)) / 1000,
    }
}

#[cfg(test)]
mod tests {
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
}
