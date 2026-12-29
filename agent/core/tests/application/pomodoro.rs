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
