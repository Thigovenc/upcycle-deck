use std::sync::{Arc, Mutex};

use crate::bus::{Event, EventBus};
use crate::domain::tasks::{Task, TaskError, TaskList};
use crate::ports::TaskRepository;

/// The to-do list. It is written in the window on this computer; phones only mark tasks.
pub struct TaskService {
    list: Mutex<TaskList>,
    repo: Arc<dyn TaskRepository>,
    bus: Arc<EventBus>,
}

impl TaskService {
    /// Fails if the list can't be read: starting empty would lose it at the first change.
    pub fn load(repo: Arc<dyn TaskRepository>, bus: Arc<EventBus>) -> anyhow::Result<Self> {
        Ok(Self {
            list: Mutex::new(repo.load()?),
            repo,
            bus,
        })
    }

    pub fn tasks(&self) -> Vec<Task> {
        self.list.lock().unwrap().tasks.clone()
    }

    pub fn event(&self) -> Event {
        Event::Tasks { tasks: self.tasks() }
    }

    pub fn add(&self, text: &str) -> anyhow::Result<()> {
        self.change(|list| list.add(text))
    }

    pub fn mark(&self, id: u32, done: bool) -> anyhow::Result<()> {
        self.change(|list| list.mark(id, done))
    }

    pub fn remove(&self, id: u32) -> anyhow::Result<()> {
        self.change(|list| {
            list.remove(id);
            Ok(())
        })
    }

    pub fn remove_done(&self) -> anyhow::Result<()> {
        self.change(|list| {
            list.remove_done();
            Ok(())
        })
    }

    /// Saves first, so what the panels show is always what is on disk.
    fn change(&self, edit: impl FnOnce(&mut TaskList) -> Result<(), TaskError>) -> anyhow::Result<()> {
        let mut list = self.list.lock().unwrap();
        let mut next = list.clone();
        edit(&mut next)?;
        self.repo.save(&next)?;
        *list = next;
        self.bus.publish(Event::Tasks {
            tasks: list.tasks.clone(),
        });
        Ok(())
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;

    #[derive(Default)]
    pub struct MemoryTasks {
        list: Mutex<TaskList>,
        full_disk: Mutex<bool>,
    }

    impl TaskRepository for MemoryTasks {
        fn load(&self) -> anyhow::Result<TaskList> {
            Ok(self.list.lock().unwrap().clone())
        }

        fn save(&self, list: &TaskList) -> anyhow::Result<()> {
            anyhow::ensure!(!*self.full_disk.lock().unwrap(), "the disk is full");
            *self.list.lock().unwrap() = list.clone();
            Ok(())
        }
    }

    pub fn service(bus: Arc<EventBus>) -> TaskService {
        TaskService::load(Arc::new(MemoryTasks::default()), bus).unwrap()
    }

    #[test]
    fn saves_and_tells_the_panels() {
        let bus = Arc::new(EventBus::new(4));
        let repo = Arc::new(MemoryTasks::default());
        let service = TaskService::load(repo.clone(), bus.clone()).unwrap();
        let mut events = bus.subscribe();

        service.add("Buy coffee").unwrap();
        assert_eq!(events.try_recv().unwrap(), service.event());
        service.mark(1, true).unwrap();
        assert!(TaskService::load(repo.clone(), bus).unwrap().tasks()[0].done);

        *repo.full_disk.lock().unwrap() = true;
        assert!(service.remove_done().is_err());
        assert_eq!(service.tasks().len(), 1, "what could not be saved did not change");
    }
}
