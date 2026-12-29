use std::fs;
use std::path::{Path, PathBuf};

use anyhow::Context;

use crate::domain::config::AgentConfig;
use crate::ports::ConfigRepository;

/// Keeps the configuration in a JSON file. Writes the default one on first start.
pub struct JsonConfigRepository {
    path: PathBuf,
}

impl JsonConfigRepository {
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into() }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    /// `<config dir>/upcycle-deck/config.json`, e.g. `%APPDATA%\upcycle-deck` or `~/.config/upcycle-deck`.
    pub fn default_path() -> PathBuf {
        dirs::config_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("upcycle-deck")
            .join("config.json")
    }
}

impl ConfigRepository for JsonConfigRepository {
    fn load(&self) -> anyhow::Result<AgentConfig> {
        if !self.path.exists() {
            let config = AgentConfig::default_for_this_os();
            self.save(&config)?;
            tracing::info!(path = %self.path.display(), "wrote the default configuration");
            return Ok(config);
        }
        let text = fs::read_to_string(&self.path).with_context(|| format!("could not read {}", self.path.display()))?;
        let config: AgentConfig =
            serde_json::from_str(&text).with_context(|| format!("{} is not valid JSON", self.path.display()))?;
        config
            .validate()
            .with_context(|| format!("{} has an invalid configuration", self.path.display()))?;
        Ok(config)
    }

    fn save(&self, config: &AgentConfig) -> anyhow::Result<()> {
        if let Some(dir) = self.path.parent() {
            fs::create_dir_all(dir).with_context(|| format!("could not create {}", dir.display()))?;
        }
        // Write aside and swap, so a crash halfway never leaves a broken file.
        let temporary = self.path.with_extension("json.tmp");
        fs::write(&temporary, serde_json::to_string_pretty(config)?)
            .and_then(|()| fs::rename(&temporary, &self.path))
            .with_context(|| format!("could not write {}", self.path.display()))
    }
}

#[cfg(test)]
#[path = "../../tests/adapters/json_config.rs"]
mod tests;
