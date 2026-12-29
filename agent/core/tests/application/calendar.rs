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
