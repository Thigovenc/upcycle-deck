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
