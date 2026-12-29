use serde::{Deserialize, Serialize};
use thiserror::Error;

use super::keys::Keys;

/// Identifier of an action, the only thing the phone ever sends to run one.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ActionId(pub String);

impl ActionId {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Something a deck button can do on the PC. Defined on the PC only.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Action {
    pub id: ActionId,
    pub label: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    #[serde(flatten)]
    pub kind: ActionKind,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum ActionKind {
    /// Start a program, for example `explorer.exe` or `gnome-calculator`.
    App {
        command: String,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        args: Vec<String>,
    },
    /// Open a web address in the default browser.
    Url { url: String },
    /// Press a keyboard shortcut, for example `Ctrl+Shift+M`, in the window that has the focus.
    Keys { keys: String },
}

/// What the phone is allowed to see about an action: never the command or its arguments.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PublicAction {
    pub id: ActionId,
    pub label: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    pub kind: &'static str,
}

#[derive(Debug, Error, PartialEq)]
pub enum ActionError {
    #[error("action id must not be empty")]
    EmptyId,
    #[error("action '{0}' has an empty command")]
    EmptyCommand(String),
    #[error("action '{id}' has an invalid url '{url}': only http and https are allowed")]
    InvalidUrl { id: String, url: String },
    #[error("action '{id}' has invalid keys '{keys}': write them as Ctrl+Shift+M")]
    InvalidKeys { id: String, keys: String },
}

impl Action {
    pub fn validate(&self) -> Result<(), ActionError> {
        if self.id.0.trim().is_empty() {
            return Err(ActionError::EmptyId);
        }
        match &self.kind {
            ActionKind::App { command, .. } if command.trim().is_empty() => {
                Err(ActionError::EmptyCommand(self.id.0.clone()))
            }
            ActionKind::Url { url } if !(url.starts_with("https://") || url.starts_with("http://")) => {
                Err(ActionError::InvalidUrl {
                    id: self.id.0.clone(),
                    url: url.clone(),
                })
            }
            ActionKind::Keys { keys } if Keys::parse(keys).is_none() => Err(ActionError::InvalidKeys {
                id: self.id.0.clone(),
                keys: keys.clone(),
            }),
            _ => Ok(()),
        }
    }

    pub fn public_view(&self) -> PublicAction {
        PublicAction {
            id: self.id.clone(),
            label: self.label.clone(),
            icon: self.icon.clone(),
            kind: match self.kind {
                ActionKind::App { .. } => "app",
                ActionKind::Url { .. } => "url",
                ActionKind::Keys { .. } => "keys",
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app(id: &str, command: &str) -> Action {
        Action {
            id: ActionId(id.into()),
            label: "Test".into(),
            icon: None,
            kind: ActionKind::App {
                command: command.into(),
                args: vec![],
            },
        }
    }

    #[test]
    fn accepts_a_valid_app_action() {
        assert_eq!(app("files", "explorer.exe").validate(), Ok(()));
    }

    #[test]
    fn rejects_an_empty_id_or_command() {
        assert_eq!(app(" ", "explorer.exe").validate(), Err(ActionError::EmptyId));
        assert_eq!(
            app("files", "").validate(),
            Err(ActionError::EmptyCommand("files".into()))
        );
    }

    #[test]
    fn rejects_urls_that_are_not_http() {
        let action = Action {
            id: ActionId("x".into()),
            label: "X".into(),
            icon: None,
            kind: ActionKind::Url {
                url: "file:///etc/passwd".into(),
            },
        };
        assert!(matches!(action.validate(), Err(ActionError::InvalidUrl { .. })));
    }

    #[test]
    fn reads_and_checks_keys() {
        let read = |keys: &str| -> Action {
            serde_json::from_value(serde_json::json!({ "id": "mute", "label": "Mute", "type": "keys", "keys": keys }))
                .unwrap()
        };
        assert_eq!(read("Ctrl+Shift+M").validate(), Ok(()));
        assert!(matches!(read("Ctrl+").validate(), Err(ActionError::InvalidKeys { .. })));
        let public = serde_json::to_string(&read("Ctrl+Shift+M").public_view()).unwrap();
        assert!(public.contains(r#""kind":"keys""#) && !public.contains("Ctrl"));
    }

    #[test]
    fn public_view_hides_the_command() {
        let json = serde_json::to_string(&app("files", "secret.exe").public_view()).unwrap();
        assert!(!json.contains("secret.exe"));
        assert!(json.contains("\"kind\":\"app\""));
    }

    #[test]
    fn reads_actions_from_json() {
        let action: Action =
            serde_json::from_str(r#"{"id":"site","label":"Site","type":"url","url":"https://example.com"}"#).unwrap();
        assert_eq!(
            action.kind,
            ActionKind::Url {
                url: "https://example.com".into()
            }
        );
    }
}
