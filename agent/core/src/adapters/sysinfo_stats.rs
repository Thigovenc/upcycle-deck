//! Readings from the `sysinfo` crate (Windows, Linux and macOS).

use std::time::Instant;

use anyhow::{Context, anyhow};
use sysinfo::{Components, Disks, Networks, System};

use crate::domain::stats::{CpuSnapshot, Disk, DisksSnapshot, MemorySnapshot, NetworkSnapshot, processor_sensor};
use crate::ports::StatsSource;

fn open_system() -> anyhow::Result<System> {
    System::new().map_err(|e| anyhow!("could not open system information: {e:?}"))
}

pub struct SysinfoCpu {
    system: System,
    sensors: Option<Components>,
}

impl SysinfoCpu {
    pub fn new() -> anyhow::Result<Self> {
        let mut system = open_system()?;
        // Usage is measured between two refreshes, so take the first one now.
        system.refresh_cpu_all();
        // On Windows this needs administrator rights, and what it finds is not the processor.
        let sensors = if cfg!(windows) {
            None
        } else {
            Components::new_with_refreshed_list().ok()
        };
        Ok(Self { system, sensors })
    }
}

impl StatsSource for SysinfoCpu {
    type Reading = CpuSnapshot;

    fn sample(&mut self) -> anyhow::Result<CpuSnapshot> {
        self.system.refresh_cpu_usage();
        let temperature = self.sensors.as_mut().and_then(|sensors| {
            let sensor = sensors.iter_mut().find(|sensor| processor_sensor(sensor.label()))?;
            sensor.refresh();
            sensor.temperature()
        });
        let cpus = self.system.cpus();
        let name = cpus
            .first()
            .map(|c| c.brand().trim().to_string())
            .filter(|n| !n.is_empty())
            .unwrap_or_else(|| "CPU".to_string());
        Ok(CpuSnapshot {
            name,
            usage: self.system.global_cpu_usage(),
            cores: cpus.iter().map(|c| c.usage()).collect(),
            temperature,
        }
        .normalized())
    }
}

pub struct SysinfoMemory {
    system: System,
}

impl SysinfoMemory {
    pub fn new() -> anyhow::Result<Self> {
        Ok(Self { system: open_system()? })
    }
}

impl StatsSource for SysinfoMemory {
    type Reading = MemorySnapshot;

    fn sample(&mut self) -> anyhow::Result<MemorySnapshot> {
        self.system.refresh_memory();
        Ok(MemorySnapshot {
            used: self.system.used_memory(),
            total: self.system.total_memory(),
        })
    }
}

/// Lists the disks again on every reading, because USB drives come and go.
pub struct SysinfoDisks;

impl StatsSource for SysinfoDisks {
    type Reading = DisksSnapshot;

    fn sample(&mut self) -> anyhow::Result<DisksSnapshot> {
        let disks = Disks::new_with_refreshed_list().map_err(|e| anyhow!("{e:?}"))?;
        let disks = disks.iter().filter(|d| !d.is_read_only()).map(|d| Disk {
            device: d.name().to_string_lossy().into_owned(),
            name: d.mount_point().to_string_lossy().trim_end_matches('\\').to_string(),
            used: d.total_space().saturating_sub(d.available_space()),
            total: d.total_space(),
        });
        Ok(DisksSnapshot::from_mounts(disks.collect()))
    }
}

pub struct SysinfoNetwork {
    networks: Networks,
    read_at: Instant,
}

impl SysinfoNetwork {
    pub fn new() -> anyhow::Result<Self> {
        let networks = Networks::new_with_refreshed_list()
            .map_err(|e| anyhow!("{e:?}"))
            .context("could not list the network interfaces")?;
        Ok(Self {
            networks,
            read_at: Instant::now(),
        })
    }
}

impl StatsSource for SysinfoNetwork {
    type Reading = NetworkSnapshot;

    fn sample(&mut self) -> anyhow::Result<NetworkSnapshot> {
        self.networks.refresh(true);
        let elapsed = self.read_at.elapsed();
        self.read_at = Instant::now();
        let outside = self
            .networks
            .iter()
            .filter(|(_, data)| !data.ip_networks().iter().any(|ip| ip.addr.is_loopback()));
        let moved = outside.map(|(_, data)| (data.received(), data.transmitted()));
        Ok(NetworkSnapshot::busiest(moved, elapsed))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_this_computer() {
        let memory = SysinfoMemory::new().unwrap().sample().unwrap();
        assert!(memory.used > 0 && memory.used <= memory.total);
        for disk in SysinfoDisks.sample().unwrap().disks {
            assert!(!disk.name.is_empty() && disk.used <= disk.total);
        }
        SysinfoNetwork::new().unwrap().sample().unwrap();
    }
}
