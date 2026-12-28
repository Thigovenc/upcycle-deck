use std::sync::{Arc, Mutex};

use anyhow::bail;

use crate::bus::{Event, EventBus};
use crate::domain::config::THEMES;
use crate::ports::ConfigRepository;

/// Knows the panel's theme and changes it on every open panel at once.
pub struct ThemeService {
    current: Mutex<String>,
    repo: Arc<dyn ConfigRepository>,
    bus: Arc<EventBus>,
}

impl ThemeService {
    pub fn new(current: String, repo: Arc<dyn ConfigRepository>, bus: Arc<EventBus>) -> Self {
        Self {
            current: Mutex::new(current),
            repo,
            bus,
        }
    }

    pub fn current(&self) -> String {
        self.current.lock().unwrap().clone()
    }

    pub fn change(&self, id: &str) -> anyhow::Result<()> {
        if !THEMES.contains(&id) {
            bail!("There is no theme called '{id}'. Themes: {}", THEMES.join(", "));
        }
        let mut current = self.current.lock().unwrap();
        // Read the file again: it may have been edited since the agent started.
        let mut config = self.repo.load()?;
        config.theme = id.into();
        self.repo.save(&config)?;
        *current = id.into();
        self.bus.publish(Event::Theme { id: id.into() });
        Ok(())
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use crate::domain::config::AgentConfig;

    pub struct MemoryConfig(pub Mutex<AgentConfig>);

    impl ConfigRepository for MemoryConfig {
        fn load(&self) -> anyhow::Result<AgentConfig> {
            Ok(self.0.lock().unwrap().clone())
        }

        fn save(&self, config: &AgentConfig) -> anyhow::Result<()> {
            *self.0.lock().unwrap() = config.clone();
            Ok(())
        }
    }

    pub fn service(bus: Arc<EventBus>) -> (ThemeService, Arc<MemoryConfig>) {
        let repo = Arc::new(MemoryConfig(Mutex::new(AgentConfig::default_for_this_os())));
        (ThemeService::new("retro".into(), repo.clone(), bus), repo)
    }

    #[test]
    fn saves_the_theme_and_tells_the_panels() {
        let bus = Arc::new(EventBus::new(4));
        let mut events = bus.subscribe();
        let (themes, repo) = service(bus);
        // Edited by hand while the agent runs.
        repo.0.lock().unwrap().layout.pages[0].name = "Edited".into();

        themes.change("modern").unwrap();

        assert_eq!(themes.current(), "modern");
        assert_eq!(events.try_recv().unwrap(), Event::Theme { id: "modern".into() });
        let saved = repo.load().unwrap();
        assert_eq!(saved.theme, "modern");
        assert_eq!(saved.layout.pages[0].name, "Edited");
    }

    #[test]
    fn refuses_a_theme_that_does_not_exist() {
        let bus = Arc::new(EventBus::new(4));
        let mut events = bus.subscribe();
        let (themes, repo) = service(bus);
        let err = themes.change("neon").unwrap_err().to_string();
        assert!(err.contains("retro, modern"));
        assert_eq!(themes.current(), "retro");
        assert_eq!(repo.load().unwrap().theme, "retro");
        assert!(events.try_recv().is_err());
    }
}
