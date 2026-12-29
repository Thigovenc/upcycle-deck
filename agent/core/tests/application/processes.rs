use super::*;
use crate::application::config::tests::service as config_service;
use crate::domain::processes::Process;

/// `game` has a process that starts another; `stubborn` does not go away.
struct FakeControl(Vec<Process>);

impl ProcessControl for FakeControl {
    fn list(&mut self) -> anyhow::Result<Vec<Process>> {
        Ok(self.0.clone())
    }

    fn end(&mut self, pid: u32) {
        self.0.retain(|p| p.pid != pid || p.name == "stubborn");
    }

    fn total_memory(&self) -> u64 {
        100
    }

    fn own_pid(&self) -> u32 {
        1
    }
}

pub fn service(bus: Arc<EventBus>, can_end: bool) -> ProcessService {
    let process = |pid, parent, name: &str| Process {
        pid,
        parent,
        name: name.into(),
        usage: 1.0,
        memory: 1,
        system: false,
    };
    let control = FakeControl(vec![
        process(1, None, "agent"),
        process(2, None, "game"),
        process(3, Some(2), "game"),
        process(4, None, "stubborn"),
    ]);
    let (configs, _) = config_service(bus.clone());
    let mut config = configs.saved().unwrap();
    config.processes.can_end = can_end;
    configs.replace(config).unwrap();
    ProcessService::new(Box::new(control), Arc::new(configs), bus)
}

#[test]
fn ends_nothing_until_it_is_turned_on() {
    let service = service(Arc::new(EventBus::new(4)), false);
    assert!(matches!(service.end("game"), Err(EndError::TurnedOff)));
    assert_eq!(service.control.lock().unwrap().list().unwrap().len(), 4);
}

#[test]
fn ends_a_whole_program_and_tells_the_panels() {
    let bus = Arc::new(EventBus::new(4));
    let service = service(bus.clone(), true);
    let mut events = bus.subscribe();
    service.end("game").unwrap();
    let Ok(Event::Processes(shown)) = events.try_recv() else {
        panic!("expected the new list");
    };
    assert!(shown.programs.iter().all(|p| p.name != "game"));
    assert!(matches!(service.end("game"), Err(EndError::NotRunning(_))));
}

#[test]
fn says_when_a_program_stays() {
    let service = service(Arc::new(EventBus::new(4)), true);
    assert!(matches!(service.end("agent"), Err(EndError::Protected(_))));
    assert!(matches!(service.end("stubborn"), Err(EndError::Refused(_))));
    assert_eq!(service.control.lock().unwrap().list().unwrap().len(), 4);
}
