use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use chrono::NaiveDate;
use serde::Serialize;

use crate::application::config::ConfigService;
use crate::bus::{Event, EventBus};
use crate::domain::calendar::{CalendarAddress, CalendarEntry, Period};
use crate::ports::{CalendarRepository, CalendarSource};

/// Calendars on the internet take hours to show changes at their address, so asking more often is no use.
const EVERY: Duration = Duration::from_secs(15 * 60);
const AFTER_AN_ERROR: Duration = Duration::from_secs(60);

/// The events of a calendar on the internet. Its address is set in the window on this computer.
pub struct CalendarService {
    state: Mutex<State>,
    source: Box<dyn CalendarSource>,
    repo: Arc<dyn CalendarRepository>,
    today: Box<dyn Fn() -> NaiveDate + Send + Sync>,
    configs: Arc<ConfigService>,
    bus: Arc<EventBus>,
}

#[derive(Default)]
struct State {
    address: Option<CalendarAddress>,
    /// Nothing until the first reading.
    entries: Option<Vec<CalendarEntry>>,
    error: Option<String>,
    next: Option<Instant>,
}

/// What the window shows. The address stays out.
#[derive(Debug, PartialEq, Serialize)]
pub struct CalendarStatus {
    pub connected: bool,
    /// Why the last reading failed.
    pub error: Option<String>,
}

impl CalendarService {
    pub fn load(
        source: Box<dyn CalendarSource>,
        repo: Arc<dyn CalendarRepository>,
        today: Box<dyn Fn() -> NaiveDate + Send + Sync>,
        configs: Arc<ConfigService>,
        bus: Arc<EventBus>,
    ) -> anyhow::Result<Self> {
        let address = repo.load()?;
        Ok(Self {
            state: Mutex::new(State {
                address,
                ..Default::default()
            }),
            source,
            repo,
            today,
            configs,
            bus,
        })
    }

    pub fn status(&self) -> CalendarStatus {
        let state = self.state.lock().unwrap();
        CalendarStatus {
            connected: state.address.is_some(),
            error: state.error.clone(),
        }
    }

    pub fn event(&self) -> Event {
        Event::Calendar {
            events: self.state.lock().unwrap().entries.clone(),
        }
    }

    /// Reads the calendar first, so a wrong address is noticed while the person is still there.
    pub fn connect(&self, address: &str) -> anyhow::Result<()> {
        let address = CalendarAddress::new(address)?;
        let entries = self.source.read(&address, Period::around((self.today)()))?;
        self.repo.save(Some(&address))?;
        self.replace(State {
            address: Some(address),
            entries: Some(entries),
            error: None,
            next: Some(Instant::now() + EVERY),
        });
        Ok(())
    }

    pub fn disconnect(&self) -> anyhow::Result<()> {
        self.repo.save(None)?;
        self.replace(State::default());
        Ok(())
    }

    fn replace(&self, state: State) {
        *self.state.lock().unwrap() = state;
        self.bus.publish(self.event());
    }

    /// Reads the calendar again from time to time, only while a phone shows it.
    pub async fn run(self: Arc<Self>) {
        let mut ticker = tokio::time::interval(Duration::from_secs(2));
        ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
        loop {
            ticker.tick().await;
            if !self.bus.has_subscribers() || !self.configs.shows("calendar") {
                continue;
            }
            let service = self.clone();
            let _ = tokio::task::spawn_blocking(move || service.refresh(Instant::now())).await;
        }
    }

    fn refresh(&self, now: Instant) {
        let address = {
            let state = self.state.lock().unwrap();
            match &state.address {
                Some(address) if state.next.is_none_or(|next| now >= next) => address.clone(),
                _ => return,
            }
        };
        let read = self.source.read(&address, Period::around((self.today)()));
        let mut state = self.state.lock().unwrap();
        // Changed in the window in the meantime.
        if state.address.as_ref() != Some(&address) {
            return;
        }
        match read {
            Ok(entries) => {
                state.next = Some(now + EVERY);
                state.error = None;
                state.entries = Some(entries);
            }
            // The events it already has are still better than none.
            Err(err) => {
                tracing::warn!("could not read the calendar: {err:#}");
                state.next = Some(now + AFTER_AN_ERROR);
                state.error = Some(format!("{err:#}"));
                return;
            }
        }
        drop(state);
        self.bus.publish(self.event());
    }
}

#[cfg(test)]
pub mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering};

    use super::*;
    use crate::application::config::tests::service as config_service;

    #[derive(Default)]
    pub struct MemoryCalendar(Mutex<Option<CalendarAddress>>);

    impl CalendarRepository for MemoryCalendar {
        fn load(&self) -> anyhow::Result<Option<CalendarAddress>> {
            Ok(self.0.lock().unwrap().clone())
        }

        fn save(&self, address: Option<&CalendarAddress>) -> anyhow::Result<()> {
            *self.0.lock().unwrap() = address.cloned();
            Ok(())
        }
    }

    /// Gives one event for the first reading, two for the second and so on. "down" in the address fails.
    #[derive(Default)]
    struct FakeCalendar(AtomicUsize);

    impl CalendarSource for FakeCalendar {
        fn read(&self, address: &CalendarAddress, period: Period) -> anyhow::Result<Vec<CalendarEntry>> {
            anyhow::ensure!(!address.as_str().contains("down"), "Could not reach the calendar");
            let count = self.0.fetch_add(1, Ordering::Relaxed) + 1;
            Ok((0..count)
                .map(|i| CalendarEntry {
                    day: period.first,
                    time: None,
                    title: format!("Event {i}"),
                })
                .collect())
        }
    }

    pub fn service(repo: Arc<MemoryCalendar>, bus: Arc<EventBus>) -> CalendarService {
        let configs = Arc::new(config_service(Arc::new(EventBus::new(4))).0);
        let today = Box::new(|| NaiveDate::from_ymd_opt(2027, 1, 5).unwrap());
        CalendarService::load(Box::<FakeCalendar>::default(), repo, today, configs, bus).unwrap()
    }

    fn count(service: &CalendarService) -> Option<usize> {
        service.state.lock().unwrap().entries.as_ref().map(Vec::len)
    }

    #[test]
    fn keeps_only_an_address_that_works() {
        let bus = Arc::new(EventBus::new(4));
        let repo = Arc::new(MemoryCalendar::default());
        let service = service(repo.clone(), bus.clone());
        let mut events = bus.subscribe();
        for wrong in ["", "http://a.com", "https://down.com/x.ics"] {
            assert!(service.connect(wrong).is_err());
        }
        assert_eq!(repo.load().unwrap(), None);
        assert!(!service.status().connected);

        service.connect("webcal://a.com/secret.ics").unwrap();
        assert!(service.status().connected && repo.load().unwrap().is_some());
        let event = events.try_recv().unwrap();
        assert_eq!(event, service.event());
        assert!(!serde_json::to_string(&event).unwrap().contains("secret"));

        service.disconnect().unwrap();
        assert_eq!(repo.load().unwrap(), None);
        assert_eq!(events.try_recv().unwrap(), Event::Calendar { events: None });
    }

    #[test]
    fn reads_again_only_when_it_is_time() {
        let repo = Arc::new(MemoryCalendar::default());
        repo.save(Some(&CalendarAddress::new("https://a.com").unwrap()))
            .unwrap();
        let service = service(repo, Arc::new(EventBus::new(4)));
        let start = Instant::now();
        assert_eq!(count(&service), None);
        for (minutes, expected) in [(0, 1), (14, 1), (15, 2), (16, 2)] {
            service.refresh(start + Duration::from_secs(minutes * 60));
            assert_eq!(count(&service), Some(expected), "after {minutes} minutes");
        }
        // Without internet the old events stay, and it tries again sooner.
        let good = service
            .state
            .lock()
            .unwrap()
            .address
            .replace(CalendarAddress::new("https://down.com").unwrap());
        let later = start + Duration::from_secs(60 * 60);
        service.refresh(later);
        assert_eq!(count(&service), Some(2));
        assert_eq!(service.status().error.as_deref(), Some("Could not reach the calendar"));
        service.state.lock().unwrap().address = good;
        service.refresh(later + AFTER_AN_ERROR);
        assert_eq!((count(&service), service.status().error), (Some(3), None));
    }
}
