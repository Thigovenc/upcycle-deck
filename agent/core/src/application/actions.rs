use std::sync::Arc;

use thiserror::Error;

use crate::application::config::ConfigService;
use crate::ports::{ActionRunner, RunError};

/// Use case: run an action by its id. The phone can only name an id; the PC decides what it does.
pub struct ActionService {
    configs: Arc<ConfigService>,
    runner: Arc<dyn ActionRunner>,
}

#[derive(Debug, Error, PartialEq)]
pub enum RunActionError {
    #[error("no action with id '{0}'")]
    NotFound(String),
    #[error("Couldn't open {label}: {source}")]
    Failed {
        label: String,
        #[source]
        source: RunError,
    },
}

impl ActionService {
    pub fn new(configs: Arc<ConfigService>, runner: Arc<dyn ActionRunner>) -> Self {
        Self { configs, runner }
    }

    pub fn run(&self, id: &str) -> Result<(), RunActionError> {
        let config = self.configs.current();
        let action = config
            .actions
            .iter()
            .find(|a| a.id.as_str() == id)
            .ok_or_else(|| RunActionError::NotFound(id.to_string()))?;
        tracing::info!(action = id, label = %action.label, "running action");
        self.runner.run(action).map_err(|source| RunActionError::Failed {
            label: action.label.clone(),
            source,
        })?;
        Ok(())
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use std::sync::Mutex;

    use super::*;
    use crate::application::config::tests::service as config_service;
    use crate::bus::EventBus;
    use crate::domain::action::Action;

    /// Records the actions it was asked to run instead of starting anything.
    #[derive(Default)]
    pub struct RecordingRunner {
        pub ran: Mutex<Vec<String>>,
    }

    impl ActionRunner for RecordingRunner {
        fn run(&self, action: &Action) -> Result<(), RunError> {
            self.ran.lock().unwrap().push(action.id.0.clone());
            Ok(())
        }
    }

    struct FailingRunner;

    impl ActionRunner for FailingRunner {
        fn run(&self, action: &Action) -> Result<(), RunError> {
            Err(RunError::Start {
                target: action.label.clone(),
                reason: "not installed".into(),
            })
        }
    }

    /// The default configuration, which has an action called `files`.
    fn configs() -> Arc<ConfigService> {
        Arc::new(config_service(Arc::new(EventBus::new(4))).0)
    }

    #[test]
    fn runs_a_known_action() {
        let runner = Arc::new(RecordingRunner::default());
        let service = ActionService::new(configs(), runner.clone());
        assert_eq!(service.run("files"), Ok(()));
        assert_eq!(*runner.ran.lock().unwrap(), vec!["files".to_string()]);
    }

    #[test]
    fn refuses_unknown_ids() {
        let runner = Arc::new(RecordingRunner::default());
        let service = ActionService::new(configs(), runner.clone());
        assert_eq!(
            service.run("rm -rf /"),
            Err(RunActionError::NotFound("rm -rf /".into()))
        );
        assert!(runner.ran.lock().unwrap().is_empty());
    }

    #[test]
    fn reports_runner_failures() {
        let service = ActionService::new(configs(), Arc::new(FailingRunner));
        let err = service.run("files").unwrap_err();
        assert!(matches!(err, RunActionError::Failed { .. }));
        assert!(err.to_string().ends_with("not installed"));
    }

    #[test]
    fn uses_the_actions_of_a_new_configuration() {
        let configs = configs();
        let service = ActionService::new(configs.clone(), Arc::new(RecordingRunner::default()));
        let mut config = configs.saved().unwrap();
        config.layout.pages[0].widgets.clear();
        config.actions.retain(|a| a.id.as_str() != "files");
        configs.replace(config).unwrap();
        assert!(matches!(service.run("files"), Err(RunActionError::NotFound(_))));
    }
}
