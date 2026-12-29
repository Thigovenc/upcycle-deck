use std::fs;
use std::path::PathBuf;

use anyhow::Context;

use crate::domain::wellness::WaterDay;
use crate::ports::WaterRepository;

/// Keeps the water marked today in a JSON file.
pub struct JsonWaterRepository {
    path: PathBuf,
}

impl JsonWaterRepository {
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into() }
    }
}

impl WaterRepository for JsonWaterRepository {
    fn load(&self) -> anyhow::Result<WaterDay> {
        if !self.path.exists() {
            return Ok(WaterDay::default());
        }
        let text = fs::read_to_string(&self.path).with_context(|| format!("could not read {}", self.path.display()))?;
        serde_json::from_str(&text).with_context(|| format!("{} is damaged", self.path.display()))
    }

    fn save(&self, day: &WaterDay) -> anyhow::Result<()> {
        fs::write(&self.path, serde_json::to_string_pretty(day)?)
            .with_context(|| format!("could not write {}", self.path.display()))
    }
}

#[cfg(test)]
#[path = "../../tests/adapters/json_water.rs"]
mod tests;
