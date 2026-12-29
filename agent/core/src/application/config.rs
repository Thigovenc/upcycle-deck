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
#[path = "../../tests/application/config.rs"]
pub mod tests;
