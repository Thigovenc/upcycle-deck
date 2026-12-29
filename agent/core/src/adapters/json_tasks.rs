use std::fs;
use std::path::PathBuf;

use anyhow::Context;

use crate::domain::tasks::TaskList;
use crate::ports::TaskRepository;

/// Keeps the to-do list in a JSON file.
pub struct JsonTaskRepository {
    path: PathBuf,
}

impl JsonTaskRepository {
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into() }
    }
}

impl TaskRepository for JsonTaskRepository {
    fn load(&self) -> anyhow::Result<TaskList> {
        if !self.path.exists() {
            return Ok(TaskList::default());
        }
        let text = fs::read_to_string(&self.path).with_context(|| format!("could not read {}", self.path.display()))?;
        serde_json::from_str(&text).with_context(|| format!("{} is damaged", self.path.display()))
    }

    /// Writes another file and then swaps them, so a power cut can't leave half a list.
    fn save(&self, list: &TaskList) -> anyhow::Result<()> {
        let new = self.path.with_extension("json.new");
        fs::write(&new, serde_json::to_string_pretty(list)?)
            .and_then(|()| fs::rename(&new, &self.path))
            .with_context(|| format!("could not write {}", self.path.display()))
    }
}

#[cfg(test)]
#[path = "../../tests/adapters/json_tasks.rs"]
mod tests;
