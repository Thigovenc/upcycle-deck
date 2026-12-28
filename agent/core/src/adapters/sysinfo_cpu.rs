use anyhow::anyhow;
use sysinfo::System;

use crate::domain::stats::CpuSnapshot;
use crate::ports::CpuSource;

/// CPU readings from the `sysinfo` crate (Windows, Linux and macOS).
pub struct SysinfoCpu {
    system: System,
}

impl SysinfoCpu {
    pub fn new() -> anyhow::Result<Self> {
        let mut system = System::new().map_err(|e| anyhow!("could not open system information: {e:?}"))?;
        // Usage is measured between two refreshes, so take the first one now.
        system.refresh_cpu_all();
        Ok(Self { system })
    }
}

impl CpuSource for SysinfoCpu {
    fn sample(&mut self) -> anyhow::Result<CpuSnapshot> {
        self.system.refresh_cpu_usage();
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
        })
    }
}
