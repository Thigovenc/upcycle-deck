use std::collections::HashSet;

use serde::{Deserialize, Serialize};
use serde_json::json;
use thiserror::Error;

use super::action::{Action, ActionError, ActionId, ActionKind};
use super::layout::{Grid, Layout, LayoutError, Page, WidgetPlacement};
use super::pomodoro::{PomodoroError, PomodoroSettings};
use super::processes::ProcessSettings;
use super::wellness::{WellnessError, WellnessSettings};

/// Everything the agent keeps on disk: theme, layout, the actions buttons can run and settings of widgets.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AgentConfig {
    #[serde(default = "default_theme")]
    pub theme: String,
    pub layout: Layout,
    #[serde(default)]
    pub actions: Vec<Action>,
    #[serde(default)]
    pub pomodoro: PomodoroSettings,
    #[serde(default)]
    pub wellness: WellnessSettings,
    #[serde(default)]
    pub processes: ProcessSettings,
}

/// The themes the panel has, one folder each in `panel/src/themes`.
pub const THEMES: [&str; 2] = ["retro", "modern"];

fn default_theme() -> String {
    THEMES[0].into()
}

#[derive(Debug, Error, PartialEq)]
pub enum ConfigError {
    #[error(transparent)]
    Layout(#[from] LayoutError),
    #[error(transparent)]
    Action(#[from] ActionError),
    #[error(transparent)]
    Pomodoro(#[from] PomodoroError),
    #[error(transparent)]
    Wellness(#[from] WellnessError),
    #[error("two actions share the id '{0}'")]
    DuplicateAction(String),
    #[error("a button points at the action '{0}', which does not exist")]
    UnknownAction(String),
}

impl AgentConfig {
    pub fn validate(&self) -> Result<(), ConfigError> {
        self.layout.validate()?;
        self.pomodoro.validate()?;
        self.wellness.validate()?;
        let mut ids = HashSet::new();
        for action in &self.actions {
            action.validate()?;
            if !ids.insert(action.id.as_str()) {
                return Err(ConfigError::DuplicateAction(action.id.0.clone()));
            }
        }
        if let Some(missing) = self.layout.referenced_actions().find(|id| !ids.contains(id)) {
            return Err(ConfigError::UnknownAction(missing.to_string()));
        }
        Ok(())
    }

    /// The configuration written on first start: a CPU widget and four buttons, and pages with
    /// system readings, the programs that use the most, what is playing, tasks and calendar, the Pomodoro, and water and breaks.
    pub fn default_for_this_os() -> Self {
        let actions = default_actions();
        let mut widgets = vec![WidgetPlacement {
            widget: "cpu".into(),
            x: 0,
            y: 0,
            w: 2,
            h: 2,
            options: json!({}),
        }];
        for (i, action) in actions.iter().enumerate() {
            let i = i as u8;
            widgets.push(WidgetPlacement {
                widget: "button".into(),
                x: 2 + i % 2,
                y: i / 2,
                w: 1,
                h: 1,
                options: json!({ "action": action.id.0 }),
            });
        }
        AgentConfig {
            theme: default_theme(),
            layout: Layout {
                grid: Grid { columns: 4, rows: 2 },
                pages: vec![
                    Page {
                        name: "Main".into(),
                        widgets,
                    },
                    Page {
                        name: "System".into(),
                        widgets: vec![
                            WidgetPlacement {
                                widget: "cpu".into(),
                                x: 0,
                                y: 0,
                                w: 2,
                                h: 1,
                                options: json!({}),
                            },
                            WidgetPlacement {
                                widget: "memory".into(),
                                x: 2,
                                y: 0,
                                w: 2,
                                h: 1,
                                options: json!({}),
                            },
                            WidgetPlacement {
                                widget: "disks".into(),
                                x: 0,
                                y: 1,
                                w: 2,
                                h: 1,
                                options: json!({}),
                            },
                            WidgetPlacement {
                                widget: "network".into(),
                                x: 2,
                                y: 1,
                                w: 2,
                                h: 1,
                                options: json!({}),
                            },
                        ],
                    },
                    Page {
                        name: "Processes".into(),
                        widgets: vec![WidgetPlacement {
                            widget: "processes".into(),
                            x: 0,
                            y: 0,
                            w: 4,
                            h: 2,
                            options: json!({}),
                        }],
                    },
                    Page {
                        name: "Media".into(),
                        widgets: vec![WidgetPlacement {
                            widget: "media".into(),
                            x: 0,
                            y: 0,
                            w: 4,
                            h: 2,
                            options: json!({}),
                        }],
                    },
                    Page {
                        name: "Today".into(),
                        widgets: vec![
                            WidgetPlacement {
                                widget: "tasks".into(),
                                x: 0,
                                y: 0,
                                w: 2,
                                h: 2,
                                options: json!({}),
                            },
                            WidgetPlacement {
                                widget: "calendar".into(),
                                x: 2,
                                y: 0,
                                w: 2,
                                h: 2,
                                options: json!({}),
                            },
                        ],
                    },
                    Page {
                        name: "Focus".into(),
                        widgets: vec![WidgetPlacement {
                            widget: "pomodoro".into(),
                            x: 0,
                            y: 0,
                            w: 4,
                            h: 2,
                            options: json!({}),
                        }],
                    },
                    Page {
                        name: "Wellness".into(),
                        widgets: vec![
                            WidgetPlacement {
                                widget: "water".into(),
                                x: 0,
                                y: 0,
                                w: 2,
                                h: 2,
                                options: json!({}),
                            },
                            WidgetPlacement {
                                widget: "breaks".into(),
                                x: 2,
                                y: 0,
                                w: 2,
                                h: 2,
                                options: json!({}),
                            },
                        ],
                    },
                ],
            },
            actions,
            pomodoro: PomodoroSettings::default(),
            wellness: WellnessSettings::default(),
            processes: ProcessSettings::default(),
        }
    }
}

fn app(id: &str, label: &str, icon: &str, command: &str, args: &[&str]) -> Action {
    Action {
        id: ActionId(id.into()),
        label: label.into(),
        icon: Some(icon.into()),
        kind: ActionKind::App {
            command: command.into(),
            args: args.iter().map(|a| a.to_string()).collect(),
        },
    }
}

fn project_site() -> Action {
    Action {
        id: ActionId("project".into()),
        label: "Project".into(),
        icon: Some("globe".into()),
        kind: ActionKind::Url {
            url: "https://github.com/Thigovenc/upcycle-deck".into(),
        },
    }
}

#[cfg(target_os = "windows")]
fn default_actions() -> Vec<Action> {
    vec![
        app("files", "Files", "folder", "explorer.exe", &[]),
        app("task-manager", "Task Mgr", "chart", "taskmgr.exe", &[]),
        app("calculator", "Calculator", "calculator", "calc.exe", &[]),
        project_site(),
    ]
}

#[cfg(target_os = "macos")]
fn default_actions() -> Vec<Action> {
    vec![
        app("files", "Finder", "folder", "open", &["-a", "Finder"]),
        app("task-manager", "Activity", "chart", "open", &["-a", "Activity Monitor"]),
        app("calculator", "Calculator", "calculator", "open", &["-a", "Calculator"]),
        project_site(),
    ]
}

#[cfg(not(any(target_os = "windows", target_os = "macos")))]
fn default_actions() -> Vec<Action> {
    let home = dirs::home_dir()
        .map(|h| h.display().to_string())
        .unwrap_or_else(|| ".".into());
    vec![
        app("files", "Files", "folder", "xdg-open", &[&home]),
        app("task-manager", "Monitor", "chart", "gnome-system-monitor", &[]),
        app("calculator", "Calculator", "calculator", "gnome-calculator", &[]),
        project_site(),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_default_config_is_valid() {
        assert_eq!(AgentConfig::default_for_this_os().validate(), Ok(()));
    }

    #[test]
    fn rejects_buttons_pointing_at_unknown_actions() {
        let mut config = AgentConfig::default_for_this_os();
        config.actions.retain(|a| a.id.as_str() != "files");
        assert_eq!(config.validate(), Err(ConfigError::UnknownAction("files".into())));
    }

    #[test]
    fn rejects_duplicate_action_ids() {
        let mut config = AgentConfig::default_for_this_os();
        let copy = config.actions[0].clone();
        config.actions.push(copy);
        assert!(matches!(config.validate(), Err(ConfigError::DuplicateAction(_))));
    }

    #[test]
    fn reads_files_from_before_the_widget_settings() {
        let mut json = serde_json::to_value(AgentConfig::default_for_this_os()).unwrap();
        for key in ["pomodoro", "wellness", "processes"] {
            json.as_object_mut().unwrap().remove(key);
        }
        let config: AgentConfig = serde_json::from_value(json).unwrap();
        assert_eq!(config, AgentConfig::default_for_this_os());
    }

    #[test]
    fn survives_a_json_round_trip() {
        let config = AgentConfig::default_for_this_os();
        let back: AgentConfig = serde_json::from_str(&serde_json::to_string(&config).unwrap()).unwrap();
        assert_eq!(back, config);
    }
}
