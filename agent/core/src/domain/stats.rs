use std::collections::{HashMap, HashSet};
use std::time::Duration;

use serde::{Deserialize, Serialize};

/// One CPU reading: overall usage and usage per logical core, in percent (0 to 100).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CpuSnapshot {
    pub name: String,
    pub usage: f32,
    pub cores: Vec<f32>,
    /// In degrees Celsius. Windows only tells it to administrators, so there it is not known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub temperature: Option<f32>,
}

/// The sensor of the whole processor among all the ones of a computer, by the names Linux gives them.
pub fn processor_sensor(label: &str) -> bool {
    let label = label.to_lowercase();
    ["package id 0", "tctl", "cpu_thermal", "cpu-thermal"]
        .iter()
        .any(|name| label.contains(name))
}

impl CpuSnapshot {
    /// Clamps values to 0..=100 and keeps one decimal, so the payload stays small and stable.
    pub fn normalized(mut self) -> Self {
        self.usage = tidy_percent(self.usage);
        self.cores = self.cores.into_iter().map(tidy_percent).collect();
        self
    }
}

fn tidy_percent(value: f32) -> f32 {
    (value.clamp(0.0, 100.0) * 10.0).round() / 10.0
}

/// Physical memory, in bytes.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct MemorySnapshot {
    pub used: u64,
    pub total: u64,
}

/// Space in one disk, in bytes.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Disk {
    /// What the disk is for the system. Mounts of the same disk share it.
    #[serde(skip)]
    pub device: String,
    /// Where it is mounted: `C:` or `/home`.
    pub name: String,
    pub used: u64,
    pub total: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct DisksSnapshot {
    pub disks: Vec<Disk>,
}

impl DisksSnapshot {
    /// Keeps the disks people know. Linux also lists start-up partitions and the same disk many times.
    pub fn from_mounts(mut disks: Vec<Disk>) -> Self {
        disks.sort_by(|a, b| a.name.cmp(&b.name));
        let mut seen = HashSet::new();
        disks.retain(|disk| {
            let startup = ["/boot", "/efi"].iter().any(|path| disk.name.starts_with(path));
            // Windows calls a disk by its label, which can be empty or repeated.
            let device = if disk.device.starts_with('/') {
                &disk.device
            } else {
                &disk.name
            };
            disk.total > 0 && !startup && seen.insert(device.clone())
        });
        Self { disks }
    }
}

/// `None` on a computer whose graphics card can't be read.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct GpuSnapshot {
    pub gpu: Option<Gpu>,
}

/// A graphics card, with its memory in bytes.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Gpu {
    pub name: String,
    /// In percent, from 0 to 100.
    pub usage: f32,
    pub memory_used: u64,
    pub memory_total: u64,
    /// In degrees Celsius.
    pub temperature: Option<f32>,
}

/// How busy a card is, from the share each program takes of each of its engines (3D, video, copies).
/// As in the Task Manager, the busiest engine tells it. The names are the ones of Windows' counters:
/// `pid_4242_luid_0x0_0x125c1_phys_0_eng_3_engtype_3d`.
pub fn busiest_engine(shares: &[(String, f64)]) -> f32 {
    let mut engines: HashMap<&str, f64> = HashMap::new();
    for (name, share) in shares {
        let engine = name.find("_phys_").map_or(name.as_str(), |at| &name[at..]);
        *engines.entry(engine).or_default() += share;
    }
    tidy_percent(engines.into_values().fold(0.0, f64::max) as f32)
}

/// How long a server on the internet took to answer.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PingSnapshot {
    pub server: String,
    /// In milliseconds, or `None` without an answer.
    pub ms: Option<u32>,
}

/// Network traffic, in bytes per second.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct NetworkSnapshot {
    pub down: u64,
    pub up: u64,
}

impl NetworkSnapshot {
    /// From the bytes each interface received and sent. Virtual interfaces (VPNs, containers) pass their
    /// traffic on to a real one, so adding them all up would count it twice: the busiest one tells it.
    pub fn busiest(moved: impl Iterator<Item = (u64, u64)>, elapsed: Duration) -> Self {
        let (down, up) = moved.fold((0, 0), |(down, up), (d, u)| (down.max(d), up.max(u)));
        let per_second = |bytes: u64| (bytes as f64 / elapsed.as_secs_f64().max(0.001)) as u64;
        Self {
            down: per_second(down),
            up: per_second(up),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn disk(device: &str, name: &str, total: u64) -> Disk {
        Disk {
            device: device.into(),
            name: name.into(),
            used: 0,
            total,
        }
    }

    fn names(disks: Vec<Disk>) -> Vec<String> {
        let kept = DisksSnapshot::from_mounts(disks).disks;
        kept.into_iter().map(|d| d.name).collect()
    }

    #[test]
    fn shows_each_disk_once() {
        let linux = vec![
            disk("/dev/sda2", "/home", 10),
            disk("/dev/sda1", "/boot/efi", 1),
            disk("/dev/sda2", "/", 10),
            disk("/dev/sdb1", "/media/usb", 5),
        ];
        assert_eq!(names(linux), ["/", "/media/usb"]);
    }

    #[test]
    fn keeps_windows_disks_with_the_same_label() {
        let windows = vec![disk("", "D:", 5), disk("", "C:", 10), disk("DVD", "E:", 0)];
        assert_eq!(names(windows), ["C:", "D:"]);
    }

    #[test]
    fn counts_traffic_through_a_vpn_once() {
        let moved = [(2000, 100), (1900, 90), (0, 0)].into_iter();
        let network = NetworkSnapshot::busiest(moved, Duration::from_secs(2));
        assert_eq!(network, NetworkSnapshot { down: 1000, up: 50 });
    }

    #[test]
    fn the_busiest_engine_tells_the_usage() {
        let share = |pid: u32, engine: &str, value: f64| (format!("pid_{pid}_luid_0x0_0x1_phys_0_{engine}"), value);
        let shares = [
            share(1, "eng_0_engtype_3d", 20.0),
            share(2, "eng_0_engtype_3d", 15.04),
            share(1, "eng_4_engtype_videodecode", 30.0),
        ];
        assert_eq!(busiest_engine(&shares), 35.0);
        assert_eq!(busiest_engine(&[share(1, "eng_0_engtype_3d", 130.0)]), 100.0);
        assert_eq!(busiest_engine(&[]), 0.0);
    }

    #[test]
    fn finds_the_sensor_of_the_processor() {
        assert!(processor_sensor("coretemp Package id 0") && processor_sensor("k10temp Tctl"));
        assert!(!processor_sensor("coretemp Core 0") && !processor_sensor("nvme Composite"));
    }

    #[test]
    fn normalizes_values() {
        let s = CpuSnapshot {
            name: "CPU".into(),
            usage: 41.2678,
            cores: vec![-3.0, 104.0, 12.34],
            temperature: None,
        }
        .normalized();
        assert_eq!(s.usage, 41.3);
        assert_eq!(s.cores, vec![0.0, 100.0, 12.3]);
    }
}
