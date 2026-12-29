use std::collections::{HashMap, HashSet};

use serde::{Deserialize, Serialize};

/// How many programs a panel shows.
const SHOWN: usize = 5;

/// Programs that must not be ended, besides the ones the adapter recognises as part of the system.
/// Without the first ones other programs lose their window, this one included. Without the rest the
/// person is logged out of a Linux desktop.
const ESSENTIAL: [&str; 21] = [
    "msedgewebview2",
    "webkitwebprocess",
    "webkitnetworkprocess",
    "systemd",
    "init",
    "dbus-daemon",
    "dbus-broker",
    "dbus-broker-launch",
    "gnome-shell",
    "gnome-session-binary",
    "plasmashell",
    "kwin_wayland",
    "kwin_x11",
    "cinnamon",
    "xfce4-session",
    "sway",
    "hyprland",
    "xorg",
    "xwayland",
    "pipewire",
    "wireplumber",
];

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ProcessSettings {
    /// Whether paired phones may end programs. Off until the person turns it on, on this computer.
    pub can_end: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Process {
    pub pid: u32,
    pub parent: Option<u32>,
    /// The name of its program, without `.exe`.
    pub name: String,
    /// Percentage of the whole processor.
    pub usage: f32,
    /// Bytes.
    pub memory: u64,
    /// Belongs to the operating system or to another user.
    pub system: bool,
}

/// All the processes of one program: a browser has dozens.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Program {
    pub name: String,
    pub usage: f32,
    pub memory: u64,
    pub can_end: bool,
    #[serde(skip)]
    pub pids: Vec<u32>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct TopPrograms {
    pub programs: Vec<Program>,
}

/// Puts processes of the same program together. `own` is the process of this agent: ending it, or what
/// started it, would cut the phone off.
pub fn programs(processes: &[Process], own: u32) -> Vec<Program> {
    let lineage = lineage(processes, own);
    let mut programs: HashMap<&str, Program> = HashMap::new();
    for process in processes {
        let program = programs.entry(&process.name).or_insert_with(|| Program {
            name: process.name.clone(),
            usage: 0.0,
            memory: 0,
            can_end: !ESSENTIAL.contains(&process.name.to_lowercase().as_str()),
            pids: vec![],
        });
        program.usage += process.usage;
        program.memory += process.memory;
        program.can_end &= !process.system && !lineage.contains(&process.pid);
        program.pids.push(process.pid);
    }
    programs.into_values().collect()
}

/// A process, its parent, the parent of that one and so on.
fn lineage(processes: &[Process], own: u32) -> HashSet<u32> {
    let parents: HashMap<u32, Option<u32>> = processes.iter().map(|p| (p.pid, p.parent)).collect();
    let mut found = HashSet::new();
    let mut next = Some(own);
    while let Some(pid) = next.filter(|pid| found.insert(*pid)) {
        next = parents.get(&pid).copied().flatten();
    }
    found
}

/// The programs that weigh the most on the computer: each one counts by its share of the processor or of
/// the memory, whichever is larger.
pub fn top(mut programs: Vec<Program>, total_memory: u64, may_end: bool) -> TopPrograms {
    let weight = |p: &Program| f64::from(p.usage).max(p.memory as f64 / total_memory.max(1) as f64 * 100.0);
    programs.sort_by(|a, b| weight(b).total_cmp(&weight(a)).then_with(|| a.name.cmp(&b.name)));
    programs.truncate(SHOWN);
    for program in &mut programs {
        program.usage = (program.usage.clamp(0.0, 100.0) * 10.0).round() / 10.0;
        program.can_end &= may_end;
    }
    TopPrograms { programs }
}

#[cfg(test)]
#[path = "../../tests/domain/processes.rs"]
mod tests;
