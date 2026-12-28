use std::sync::{Arc, Mutex};
use std::time::Instant;

use tokio::sync::Notify;

use crate::application::config::ConfigService;
use crate::bus::{Event, EventBus};
use crate::domain::pomodoro::{Command, Pomodoro};

/// The one timer every panel shows. It lives on the PC, so it goes on while a phone is away.
pub struct PomodoroService {
    timer: Mutex<Pomodoro>,
    configs: Arc<ConfigService>,
    bus: Arc<EventBus>,
    changed: Notify,
}

impl PomodoroService {
    pub fn new(configs: Arc<ConfigService>, bus: Arc<EventBus>) -> Self {
        Self {
            timer: Mutex::default(),
            configs,
            bus,
            changed: Notify::new(),
        }
    }

    pub fn apply(&self, command: Command) {
        let mut timer = self.timer.lock().unwrap();
        timer.apply(command, &self.configs.current().pomodoro, Instant::now());
        self.bus.publish(self.event_of(&timer, false));
        self.changed.notify_one();
    }

    /// What a panel shows when it arrives.
    pub fn event(&self) -> Event {
        self.event_of(&self.timer.lock().unwrap(), false)
    }

    /// Moves from phase to phase as the time runs out. Never returns.
    pub async fn run(&self) {
        loop {
            let ends = self.timer.lock().unwrap().ends();
            match ends {
                Some(ends) => tokio::select! {
                    () = tokio::time::sleep_until(ends.into()) => self.finish_if_due(Instant::now()),
                    () = self.changed.notified() => {}
                },
                None => self.changed.notified().await,
            }
        }
    }

    fn finish_if_due(&self, now: Instant) {
        let mut timer = self.timer.lock().unwrap();
        if timer.finish_if_due(&self.configs.current().pomodoro, now) {
            self.bus.publish(self.event_of(&timer, true));
        }
    }

    fn event_of(&self, timer: &Pomodoro, finished: bool) -> Event {
        Event::Pomodoro {
            view: timer.view(&self.configs.current().pomodoro, Instant::now()),
            finished,
        }
    }
}

#[cfg(test)]
pub mod tests {
    use std::time::Duration;

    use super::*;
    use crate::application::config::tests::service as config_service;

    pub fn service(bus: Arc<EventBus>) -> PomodoroService {
        PomodoroService::new(Arc::new(config_service(bus.clone()).0), bus)
    }

    #[test]
    fn tells_every_panel_what_changed() {
        let bus = Arc::new(EventBus::new(4));
        let mut events = bus.subscribe();
        let pomodoro = service(bus);
        pomodoro.apply(Command::Start);
        let Event::Pomodoro { view, finished } = events.try_recv().unwrap() else {
            panic!("expected the timer");
        };
        assert!(view.running && !finished);

        pomodoro.finish_if_due(Instant::now());
        assert!(events.try_recv().is_err(), "there is still time left");
        pomodoro.finish_if_due(Instant::now() + Duration::from_secs(25 * 60));
        assert!(matches!(events.try_recv(), Ok(Event::Pomodoro { finished: true, .. })));
    }
}
