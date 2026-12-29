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
