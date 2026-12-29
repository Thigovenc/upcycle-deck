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
    #[error("{label} didn't work: {source}")]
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
#[path = "../../tests/application/actions.rs"]
pub(crate) mod tests;
