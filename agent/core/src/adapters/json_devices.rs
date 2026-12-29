use std::fs;
use std::path::PathBuf;

use anyhow::Context;

use crate::domain::device::PairedDevice;
use crate::ports::DeviceRepository;

/// Keeps the paired devices in a JSON file.
pub struct JsonDeviceRepository {
    path: PathBuf,
}

impl JsonDeviceRepository {
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into() }
    }
}

impl DeviceRepository for JsonDeviceRepository {
    fn load(&self) -> anyhow::Result<Vec<PairedDevice>> {
        if !self.path.exists() {
            return Ok(Vec::new());
        }
        let text = fs::read_to_string(&self.path).with_context(|| format!("could not read {}", self.path.display()))?;
        serde_json::from_str(&text)
            .with_context(|| format!("{} is damaged; delete it to pair again", self.path.display()))
    }

    /// Writes a new file and swaps it in, so a crash never leaves half a list behind.
    fn save(&self, devices: &[PairedDevice]) -> anyhow::Result<()> {
        let temporary = self.path.with_extension("json.tmp");
        fs::write(&temporary, serde_json::to_string_pretty(devices)?)
            .with_context(|| format!("could not write {}", temporary.display()))?;
        fs::rename(&temporary, &self.path).with_context(|| format!("could not write {}", self.path.display()))
    }
}

#[cfg(test)]
#[path = "../../tests/adapters/json_devices.rs"]
mod tests;
