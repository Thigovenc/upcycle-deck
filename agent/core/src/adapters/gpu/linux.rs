//! AMD cards through the files of their driver, and NVIDIA ones through `nvidia-smi`. Intel's don't tell
//! their usage without administrator rights. macOS uses this too, where neither exists.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::domain::stats::{Gpu, GpuSnapshot};
use crate::ports::StatsSource;

#[derive(Default)]
pub struct LinuxGpu {
    /// Without the program there is no point in trying to start it every time.
    no_nvidia: bool,
}

impl StatsSource for LinuxGpu {
    type Reading = GpuSnapshot;

    fn sample(&mut self) -> anyhow::Result<GpuSnapshot> {
        let mut cards = amd(Path::new("/sys/class/drm"));
        if !self.no_nvidia {
            let asked = "--query-gpu=utilization.gpu,memory.used,memory.total,temperature.gpu,name";
            match Command::new("nvidia-smi")
                .args([asked, "--format=csv,noheader,nounits"])
                .output()
            {
                Ok(output) => cards.extend(String::from_utf8_lossy(&output.stdout).lines().filter_map(nvidia)),
                Err(_) => self.no_nvidia = true,
            }
        }
        Ok(GpuSnapshot {
            gpu: cards.into_iter().max_by_key(|card| card.memory_total),
        })
    }
}

fn number(path: PathBuf) -> Option<u64> {
    fs::read_to_string(path).ok()?.trim().parse().ok()
}

fn entries(dir: &Path) -> impl Iterator<Item = PathBuf> {
    fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
}

fn amd(drm: &Path) -> Vec<Gpu> {
    let mut cards = Vec::new();
    for card in entries(drm) {
        // Its outputs are there too, as `card0-HDMI-A-1`, and lead to the same card.
        if card
            .file_name()
            .is_some_and(|name| name.to_string_lossy().contains('-'))
        {
            continue;
        }
        let device = card.join("device");
        let read = |file: &str| number(device.join(file));
        let (Some(usage), Some(used), Some(total)) = (
            read("gpu_busy_percent"),
            read("mem_info_vram_used"),
            read("mem_info_vram_total"),
        ) else {
            continue;
        };
        cards.push(Gpu {
            name: "AMD graphics".into(),
            usage: usage.min(100) as f32,
            memory_used: used,
            memory_total: total,
            temperature: entries(&device.join("hwmon"))
                .find_map(|sensor| number(sensor.join("temp1_input")))
                .map(|thousandths| thousandths as f32 / 1000.0),
        });
    }
    cards
}

/// A line such as `29, 1716, 8188, 51, NVIDIA GeForce RTX 4060`, with the memory in MiB.
fn nvidia(line: &str) -> Option<Gpu> {
    let mut parts = line.splitn(5, ',').map(str::trim);
    let mut next = || parts.next();
    let usage: f32 = next()?.parse().ok()?;
    let used: u64 = next()?.parse().ok()?;
    let total: u64 = next()?.parse().ok()?;
    Some(Gpu {
        usage: usage.clamp(0.0, 100.0),
        memory_used: used << 20,
        memory_total: total << 20,
        temperature: next()?.parse().ok(),
        name: next()?.into(),
    })
}

#[cfg(test)]
#[path = "../../../tests/adapters/gpu/linux.rs"]
mod tests;
