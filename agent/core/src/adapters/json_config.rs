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
            if let Some(dir) = self.path.parent() {
                fs::create_dir_all(dir).with_context(|| format!("could not create {}", dir.display()))?;
            }
            fs::write(&self.path, serde_json::to_string_pretty(&config)?)
                .with_context(|| format!("could not write {}", self.path.display()))?;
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
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_file(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("upcycle-test-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        dir.join("config.json")
    }

    #[test]
    fn writes_and_reads_the_default_config() {
        let path = temp_file("default");
        let repo = JsonConfigRepository::new(&path);
        let first = repo.load().unwrap();
        assert!(path.exists());
        assert_eq!(repo.load().unwrap(), first);
    }

    #[test]
    fn rejects_an_invalid_config() {
        let path = temp_file("invalid");
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, r#"{"layout":{"grid":{"columns":4,"rows":2},"pages":[]}}"#).unwrap();
        let err = JsonConfigRepository::new(&path).load().unwrap_err();
        assert!(format!("{err:#}").contains("at least one page"));
    }
}
