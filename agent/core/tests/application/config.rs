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
