use serde::{Deserialize, Serialize};
use thiserror::Error;

const LONGEST: usize = 200;
const MOST: usize = 100;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Task {
    pub id: u32,
    pub text: String,
    #[serde(default)]
    pub done: bool,
}

/// The to-do list, in the order the tasks were written.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct TaskList {
    /// Ids are never used again, so a phone with an old list can't mark the wrong task.
    last_id: u32,
    pub tasks: Vec<Task>,
}

#[derive(Debug, Error, PartialEq)]
pub enum TaskError {
    #[error("Write the task first")]
    Empty,
    #[error("A task can have up to {LONGEST} letters")]
    TooLong,
    #[error("The list is full. Remove some tasks first")]
    Full,
    #[error("This task is not on the list any more")]
    Missing,
}

impl TaskList {
    pub fn add(&mut self, text: &str) -> Result<(), TaskError> {
        let text: String = text.chars().map(|c| if c.is_control() { ' ' } else { c }).collect();
        let text = text.trim();
        if text.is_empty() {
            return Err(TaskError::Empty);
        }
        if text.chars().count() > LONGEST {
            return Err(TaskError::TooLong);
        }
        if self.tasks.len() >= MOST {
            return Err(TaskError::Full);
        }
        self.last_id += 1;
        self.tasks.push(Task {
            id: self.last_id,
            text: text.into(),
            done: false,
        });
        Ok(())
    }

    pub fn mark(&mut self, id: u32, done: bool) -> Result<(), TaskError> {
        let task = self.tasks.iter_mut().find(|t| t.id == id).ok_or(TaskError::Missing)?;
        task.done = done;
        Ok(())
    }

    pub fn remove(&mut self, id: u32) {
        self.tasks.retain(|t| t.id != id);
    }

    pub fn remove_done(&mut self) {
        self.tasks.retain(|t| !t.done);
    }
}

#[cfg(test)]
#[path = "../../tests/domain/tasks.rs"]
mod tests;
