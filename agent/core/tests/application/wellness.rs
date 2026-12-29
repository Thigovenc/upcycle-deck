use std::collections::BTreeSet;

use super::*;
use crate::application::config::tests::service as config_service;

#[derive(Default)]
pub struct MemoryWater(Mutex<WaterDay>);

impl WaterRepository for MemoryWater {
    fn load(&self) -> anyhow::Result<WaterDay> {
        Ok(self.0.lock().unwrap().clone())
    }

    fn save(&self, day: &WaterDay) -> anyhow::Result<()> {
        *self.0.lock().unwrap() = day.clone();
        Ok(())
    }
}

fn on_day(today: &Arc<Mutex<String>>, repo: Arc<MemoryWater>, bus: Arc<EventBus>) -> WellnessService {
    let today = today.clone();
    let configs = Arc::new(config_service(bus.clone()).0);
    WellnessService::new(repo, Box::new(move || today.lock().unwrap().clone()), configs, bus)
}

pub fn service(bus: Arc<EventBus>) -> WellnessService {
    on_day(&Arc::new(Mutex::new("2026-12-28".into())), Arc::default(), bus)
}

fn water(taken: &[Period]) -> Event {
    Event::Water {
        goal_ml: 2000,
        taken: BTreeSet::from_iter(taken.iter().copied()),
    }
}

#[test]
fn remembers_the_water_until_midnight() {
    let bus = Arc::new(EventBus::new(4));
    let mut events = bus.subscribe();
    let today = Arc::new(Mutex::new("2026-12-28".to_string()));
    let repo = Arc::new(MemoryWater::default());
    let first = on_day(&today, repo.clone(), bus.clone());
    first.mark_water(Period::Morning, true).unwrap();
    assert_eq!(events.try_recv().unwrap(), water(&[Period::Morning]));

    // The agent was started again on the same day.
    let second = on_day(&today, repo.clone(), bus.clone());
    assert_eq!(second.water_event(), water(&[Period::Morning]));
    second.tick(Instant::now());
    assert!(events.try_recv().is_err(), "nothing changed");

    *today.lock().unwrap() = "2026-12-29".into();
    second.tick(Instant::now());
    assert_eq!(events.try_recv().unwrap(), water(&[]));
    assert_eq!(on_day(&today, repo, bus).water_event(), water(&[]));
}

#[test]
fn calls_the_panels_when_it_is_time_to_get_up() {
    let bus = Arc::new(EventBus::new(4));
    let mut events = bus.subscribe();
    let wellness = service(bus);
    let hour = Instant::now() + Duration::from_secs(3600);
    wellness.tick(hour);
    assert!(matches!(events.try_recv(), Ok(Event::Breaks { finished: true, .. })));
    wellness.tick(hour);
    assert!(events.try_recv().is_err(), "once is enough");
    wellness.restart_break();
    let Ok(Event::Breaks { view, finished: false }) = events.try_recv() else {
        panic!("expected the reminder to start again");
    };
    assert!(view.left_ms > 3_590_000);
}
