use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime};

use crate::application::config::ConfigService;
use crate::bus::{Event, EventBus};
use crate::domain::wellness::{BreakTimer, Period, WaterDay};
use crate::ports::WaterRepository;

/// A gap this long between two looks at the clock means the computer was asleep.
const ASLEEP: Duration = Duration::from_secs(90);

/// The water marked today and the reminder to get up from the chair.
pub struct WellnessService {
    water: Mutex<WaterDay>,
    sitting: Mutex<BreakTimer>,
    repo: Arc<dyn WaterRepository>,
    today: Box<dyn Fn() -> String + Send + Sync>,
    configs: Arc<ConfigService>,
    bus: Arc<EventBus>,
}

impl WellnessService {
    pub fn new(
        repo: Arc<dyn WaterRepository>,
        today: Box<dyn Fn() -> String + Send + Sync>,
        configs: Arc<ConfigService>,
        bus: Arc<EventBus>,
    ) -> Self {
        // The marks of one day are not worth stopping the agent for.
        let water = repo.load().unwrap_or_else(|err| {
            tracing::warn!("today's water starts empty: {err:#}");
            WaterDay::default()
        });
        Self {
            water: Mutex::new(water.on(&today())),
            sitting: Mutex::new(BreakTimer::new(Instant::now())),
            repo,
            today,
            configs,
            bus,
        }
    }

    pub fn mark_water(&self, period: Period, taken: bool) -> anyhow::Result<()> {
        let mut water = self.water.lock().unwrap();
        let mut next = water.clone().on(&(self.today)());
        next.mark(period, taken);
        self.repo.save(&next)?;
        *water = next;
        self.bus.publish(self.water_event_of(&water));
        Ok(())
    }

    /// The person got up: count from the beginning again.
    pub fn restart_break(&self) {
        let mut sitting = self.sitting.lock().unwrap();
        *sitting = BreakTimer::new(Instant::now());
        self.bus.publish(self.break_event_of(&sitting, false));
    }

    pub fn water_event(&self) -> Event {
        self.water_event_of(&self.water.lock().unwrap())
    }

    pub fn break_event(&self) -> Event {
        self.break_event_of(&self.sitting.lock().unwrap(), false)
    }

    /// Looks at the clock every second, for the reminder and for midnight. Never returns.
    pub async fn run(&self) {
        let mut ticker = tokio::time::interval(Duration::from_secs(1));
        ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
        let mut last = SystemTime::now();
        loop {
            ticker.tick().await;
            let now = SystemTime::now();
            // Nobody was sitting there while the computer slept.
            if now.duration_since(last).is_ok_and(|gap| gap > ASLEEP) {
                self.restart_break();
            }
            last = now;
            self.tick(Instant::now());
        }
    }

    fn tick(&self, now: Instant) {
        let mut sitting = self.sitting.lock().unwrap();
        if sitting.just_ended(&self.configs.current().wellness, now) {
            self.bus.publish(self.break_event_of(&sitting, true));
        }
        drop(sitting);

        let today = (self.today)();
        let mut water = self.water.lock().unwrap();
        if water.date != today {
            *water = std::mem::take(&mut *water).on(&today);
            self.bus.publish(self.water_event_of(&water));
        }
    }

    fn water_event_of(&self, water: &WaterDay) -> Event {
        Event::Water {
            goal_ml: self.configs.current().wellness.water_ml,
            taken: water.taken.clone(),
        }
    }

    fn break_event_of(&self, sitting: &BreakTimer, finished: bool) -> Event {
        Event::Breaks {
            view: sitting.view(&self.configs.current().wellness, Instant::now()),
            finished,
        }
    }
}

#[cfg(test)]
pub mod tests {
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
}
