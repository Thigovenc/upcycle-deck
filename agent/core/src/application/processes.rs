use std::sync::{Arc, Mutex};
use std::time::Duration;

use thiserror::Error;

use crate::application::config::ConfigService;
use crate::bus::{Event, EventBus};
use crate::domain::processes::{programs, top};
use crate::ports::ProcessControl;

const EVERY: Duration = Duration::from_secs(2);

#[derive(Debug, Error)]
pub enum EndError {
    #[error("Ending programs is turned off. Turn it on in the editor, on the PC.")]
    TurnedOff,
    #[error("{0} is not running any more")]
    NotRunning(String),
    #[error("{0} can't be ended from here, because the PC needs it")]
    Protected(String),
    #[error("The PC did not let {0} be ended")]
    Refused(String),
    #[error("The PC could not list its programs")]
    Failed(#[from] anyhow::Error),
}

/// The programs that weigh the most on this computer, and a way to end one.
pub struct ProcessService {
    control: Mutex<Box<dyn ProcessControl>>,
    configs: Arc<ConfigService>,
    bus: Arc<EventBus>,
}

impl ProcessService {
    pub fn new(control: Box<dyn ProcessControl>, configs: Arc<ConfigService>, bus: Arc<EventBus>) -> Self {
        Self {
            control: Mutex::new(control),
            configs,
            bus,
        }
    }

    /// Publishes the list every two seconds, while a phone is connected and a page has the widget:
    /// going through every process takes more work than the other readings. Never returns.
    pub async fn run(self: Arc<Self>) {
        let mut ticker = tokio::time::interval(EVERY);
        ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
        loop {
            ticker.tick().await;
            if !self.bus.has_subscribers() || !self.is_shown() {
                continue;
            }
            let service = self.clone();
            let _ = tokio::task::spawn_blocking(move || {
                if let Err(err) = service.publish() {
                    tracing::warn!("could not list the programs: {err:#}");
                }
            })
            .await;
        }
    }

    fn is_shown(&self) -> bool {
        let config = self.configs.current();
        let mut widgets = config.layout.pages.iter().flat_map(|page| &page.widgets);
        widgets.any(|w| w.widget == "processes")
    }

    fn publish(&self) -> anyhow::Result<()> {
        let mut control = self.control.lock().unwrap();
        let running = programs(&control.list()?, control.own_pid());
        let may_end = self.configs.current().processes.can_end;
        self.bus
            .publish(Event::Processes(top(running, control.total_memory(), may_end)));
        Ok(())
    }

    /// Ends every process of a program, and waits until they are gone. Takes up to a few seconds.
    pub fn end(&self, name: &str) -> Result<(), EndError> {
        if !self.configs.current().processes.can_end {
            return Err(EndError::TurnedOff);
        }
        self.end_all(name)?;
        self.publish()?;
        Ok(())
    }

    fn end_all(&self, name: &str) -> Result<(), EndError> {
        let mut control = self.control.lock().unwrap();
        // Looks again right now: the phone's list may be old, and so may be its idea of what is allowed.
        let mut processes = control.list()?;
        let program = programs(&processes, control.own_pid())
            .into_iter()
            .find(|p| p.name == name)
            .ok_or_else(|| EndError::NotRunning(name.into()))?;
        if !program.can_end {
            return Err(EndError::Protected(name.into()));
        }
        for attempt in 0..10 {
            processes.retain(|p| program.pids.contains(&p.pid) && p.name == name);
            if processes.is_empty() {
                tracing::info!(name, "ended a program for a phone");
                return Ok(());
            }
            for process in &processes {
                // The first process of a program usually takes the others with it.
                let is_first = process.parent.is_none_or(|pid| !program.pids.contains(&pid));
                if is_first || attempt > 0 {
                    control.end(process.pid);
                }
            }
            std::thread::sleep(Duration::from_millis(150));
            processes = control.list()?;
        }
        Err(EndError::Refused(name.into()))
    }
}

#[cfg(test)]
pub mod tests {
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
}
