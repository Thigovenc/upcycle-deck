use std::collections::HashMap;
use std::sync::Arc;

use thiserror::Error;

use crate::domain::action::{Action, ActionId};
use crate::ports::{ActionRunner, RunError};

/// Use case: run an action by its id. The phone can only name an id; the PC decides what it does.
pub struct ActionService {
    actions: HashMap<ActionId, Action>,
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
    pub fn new(actions: &[Action], runner: Arc<dyn ActionRunner>) -> Self {
        Self {
            actions: actions.iter().map(|a| (a.id.clone(), a.clone())).collect(),
            runner,
        }
    }

    pub fn run(&self, id: &str) -> Result<(), RunActionError> {
        let action = self
            .actions
            .get(&ActionId(id.to_string()))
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
    use crate::domain::action::ActionKind;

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

    pub fn sample_action() -> Action {
        Action {
            id: ActionId("files".into()),
            label: "Files".into(),
            icon: None,
            kind: ActionKind::App {
                command: "explorer.exe".into(),
                args: vec![],
            },
        }
    }

    #[test]
    fn runs_a_known_action() {
        let runner = Arc::new(RecordingRunner::default());
        let service = ActionService::new(&[sample_action()], runner.clone());
        assert_eq!(service.run("files"), Ok(()));
        assert_eq!(*runner.ran.lock().unwrap(), vec!["files".to_string()]);
    }

    #[test]
    fn refuses_unknown_ids() {
        let runner = Arc::new(RecordingRunner::default());
        let service = ActionService::new(&[sample_action()], runner.clone());
        assert_eq!(
            service.run("rm -rf /"),
            Err(RunActionError::NotFound("rm -rf /".into()))
        );
        assert!(runner.ran.lock().unwrap().is_empty());
    }

    #[test]
    fn reports_runner_failures() {
        let service = ActionService::new(&[sample_action()], Arc::new(FailingRunner));
        let err = service.run("files").unwrap_err();
        assert!(matches!(err, RunActionError::Failed { .. }));
        assert_eq!(err.to_string(), "Couldn't open Files: 'Files' not installed");
    }
}
