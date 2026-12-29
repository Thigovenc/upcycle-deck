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
            if !self.bus.has_subscribers() || !self.configs.shows("processes") {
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
#[path = "../../tests/application/processes.rs"]
pub mod tests;
