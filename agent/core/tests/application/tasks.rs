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
