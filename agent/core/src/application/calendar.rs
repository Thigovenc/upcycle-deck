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
#[path = "../../tests/application/calendar.rs"]
pub mod tests;
