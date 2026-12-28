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
mod tests {
    use super::*;
    use crate::domain::wellness::Period;

    #[test]
    fn saves_the_day() {
        let dir = std::env::temp_dir().join(format!("upcycle-test-{}-water", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let repo = JsonWaterRepository::new(dir.join("water.json"));
        assert_eq!(repo.load().unwrap(), WaterDay::default());
        let mut day = WaterDay::default().on("2026-12-28");
        day.mark(Period::Afternoon, true);
        repo.save(&day).unwrap();
        assert_eq!(repo.load().unwrap(), day);
        fs::write(dir.join("water.json"), "{").unwrap();
        assert!(repo.load().is_err());
    }
}
