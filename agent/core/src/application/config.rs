use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::{Arc, Mutex};

use anyhow::bail;

use crate::bus::{Event, EventBus};
use crate::domain::config::{AgentConfig, THEMES};
use crate::ports::ConfigRepository;

/// Holds the configuration in use, saves changes to it and tells every open panel.
///
/// Only this computer can reach the methods that change it (the terminal and the editor's window):
/// a configuration says which programs the buttons start, so no phone may write one.
pub struct ConfigService {
    current: Mutex<Arc<AgentConfig>>,
    repo: Arc<dyn ConfigRepository>,
    bus: Arc<EventBus>,
}

impl ConfigService {
    pub fn load(repo: Arc<dyn ConfigRepository>, bus: Arc<EventBus>) -> anyhow::Result<Self> {
        Ok(Self {
            current: Mutex::new(Arc::new(repo.load()?)),
            repo,
            bus,
        })
    }

    pub fn current(&self) -> Arc<AgentConfig> {
        self.current.lock().unwrap().clone()
    }

    /// Whether any page has this widget.
    pub fn shows(&self, widget: &str) -> bool {
        let config = self.current();
        let mut widgets = config.layout.pages.iter().flat_map(|page| &page.widgets);
        widgets.any(|w| w.widget == widget)
    }

    /// The configuration as it is on disk, which may have been edited by hand since the agent started.
    pub fn saved(&self) -> anyhow::Result<AgentConfig> {
        self.repo.load()
    }

    pub fn change_theme(&self, id: &str) -> anyhow::Result<()> {
        let mut config = self.saved()?;
        config.theme = id.into();
        self.replace(config)
    }

    /// Checks, saves and starts using a new configuration. On any error the old one stays.
    pub fn replace(&self, config: AgentConfig) -> anyhow::Result<()> {
        if !THEMES.contains(&config.theme.as_str()) {
            bail!(
                "There is no theme called '{}'. Themes: {}",
                config.theme,
                THEMES.join(", ")
            );
        }
        config.validate()?;
        let mut current = self.current.lock().unwrap();
        self.repo.save(&config)?;
        let before = std::mem::replace(&mut *current, Arc::new(config));
        if before.theme != current.theme {
            self.bus.publish(theme_event(&current));
        }
        if revision(&before) != revision(&current) {
            self.bus.publish(layout_event(&current));
        }
        Ok(())
    }
}

pub fn theme_event(config: &AgentConfig) -> Event {
    Event::Theme {
        id: config.theme.clone(),
    }
}

pub fn layout_event(config: &AgentConfig) -> Event {
    Event::Layout {
        revision: revision(config),
    }
}

/// Changes whenever a panel has to draw its pages again. The theme is left out: it needs no redrawing.
/// The settings of widgets are in: drawing again asks for what they show again.
pub fn revision(config: &AgentConfig) -> String {
    let actions: Vec<_> = config.actions.iter().map(|a| a.public_view()).collect();
    let shown = serde_json::json!([config.layout, actions, config.pomodoro, config.wellness]).to_string();
    let mut hasher = DefaultHasher::new();
    shown.hash(&mut hasher);
    format!("{:016x}", hasher.finish())
}

#[cfg(test)]
pub mod tests {
    use super::*;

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

    pub fn service(bus: Arc<EventBus>) -> (ConfigService, Arc<MemoryConfig>) {
        let repo = Arc::new(MemoryConfig(Mutex::new(AgentConfig::default_for_this_os())));
        (ConfigService::load(repo.clone(), bus).unwrap(), repo)
    }

    #[test]
    fn saves_the_theme_and_tells_the_panels() {
        let bus = Arc::new(EventBus::new(4));
        let mut events = bus.subscribe();
        let (configs, _) = service(bus);

        configs.change_theme("modern").unwrap();

        assert_eq!(configs.current().theme, "modern");
        assert_eq!(configs.saved().unwrap().theme, "modern");
        assert_eq!(events.try_recv().unwrap(), Event::Theme { id: "modern".into() });
        assert!(events.try_recv().is_err(), "the pages did not change");
    }

    #[test]
    fn changing_the_theme_keeps_edits_made_by_hand() {
        let (configs, repo) = service(Arc::new(EventBus::new(4)));
        repo.0.lock().unwrap().layout.pages[0].name = "Edited".into();
        configs.change_theme("modern").unwrap();
        assert_eq!(configs.current().layout.pages[0].name, "Edited");
    }

    #[test]
    fn a_new_layout_tells_the_panels_to_draw_it() {
        let bus = Arc::new(EventBus::new(4));
        let mut events = bus.subscribe();
        let (configs, _) = service(bus);
        let mut config = configs.saved().unwrap();
        config.layout.pages[0].widgets.pop();

        configs.replace(config.clone()).unwrap();

        assert_eq!(*configs.current(), config);
        assert_eq!(events.try_recv().unwrap(), layout_event(&config));
    }

    #[test]
    fn an_invalid_configuration_changes_nothing() {
        let bus = Arc::new(EventBus::new(4));
        let mut events = bus.subscribe();
        let (configs, _) = service(bus);
        let before = configs.current();

        assert!(
            configs
                .change_theme("neon")
                .unwrap_err()
                .to_string()
                .contains("retro, modern")
        );
        let mut config = configs.saved().unwrap();
        config.actions.clear();
        assert!(configs.replace(config).is_err());

        assert_eq!(configs.current(), before);
        assert_eq!(configs.saved().unwrap(), *before);
        assert!(events.try_recv().is_err());
    }
}
