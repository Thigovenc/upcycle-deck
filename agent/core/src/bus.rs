//! In-process event bus. Collectors publish, phone connections subscribe to the topics they show.

use std::collections::BTreeSet;

use serde::Serialize;
use tokio::sync::broadcast;

use crate::domain::ai::AiSessions;
use crate::domain::calendar::CalendarEntry;
use crate::domain::media::MediaState;
use crate::domain::pomodoro::PomodoroView;
use crate::domain::processes::TopPrograms;
use crate::domain::stats::{CpuSnapshot, DisksSnapshot, GpuSnapshot, MemorySnapshot, NetworkSnapshot, PingSnapshot};
use crate::domain::tasks::Task;
use crate::domain::wellness::{BreakView, Period};

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "type")]
pub enum Event {
    #[serde(rename = "stats.cpu")]
    Cpu(CpuSnapshot),
    #[serde(rename = "stats.memory")]
    Memory(MemorySnapshot),
    #[serde(rename = "stats.disks")]
    Disks(DisksSnapshot),
    #[serde(rename = "stats.network")]
    Network(NetworkSnapshot),
    #[serde(rename = "stats.gpu")]
    Gpu(GpuSnapshot),
    #[serde(rename = "stats.ping")]
    Ping(PingSnapshot),
    #[serde(rename = "stats.processes")]
    Processes(TopPrograms),
    #[serde(rename = "ai.sessions")]
    AiSessions(AiSessions),
    #[serde(rename = "media")]
    Media(MediaState),
    #[serde(rename = "tasks")]
    Tasks { tasks: Vec<Task> },
    /// Nothing when no calendar is connected, or it was not read yet.
    #[serde(rename = "calendar")]
    Calendar { events: Option<Vec<CalendarEntry>> },
    #[serde(rename = "theme")]
    Theme { id: String },
    /// The pages or the buttons changed; panels ask for them again.
    #[serde(rename = "layout")]
    Layout { revision: String },
    #[serde(rename = "pomodoro")]
    Pomodoro {
        #[serde(flatten)]
        view: PomodoroView,
        /// The time of the previous phase has just run out, so panels call for attention.
        finished: bool,
    },
    #[serde(rename = "water")]
    Water { goal_ml: u16, taken: BTreeSet<Period> },
    #[serde(rename = "breaks")]
    Breaks {
        #[serde(flatten)]
        view: BreakView,
        /// It has just become time to get up, so panels call for attention.
        finished: bool,
    },
}

impl Event {
    pub fn topic(&self) -> &'static str {
        match self {
            Event::Cpu(_) => "stats.cpu",
            Event::Memory(_) => "stats.memory",
            Event::Disks(_) => "stats.disks",
            Event::Network(_) => "stats.network",
            Event::Gpu(_) => "stats.gpu",
            Event::Ping(_) => "stats.ping",
            Event::Processes(_) => "stats.processes",
            Event::AiSessions(_) => "ai.sessions",
            Event::Media(_) => "media",
            Event::Tasks { .. } => "tasks",
            Event::Calendar { .. } => "calendar",
            Event::Theme { .. } => "theme",
            Event::Layout { .. } => "layout",
            Event::Pomodoro { .. } => "pomodoro",
            Event::Water { .. } => "water",
            Event::Breaks { .. } => "breaks",
        }
    }
}

pub struct EventBus {
    tx: broadcast::Sender<Event>,
}

impl EventBus {
    pub fn new(capacity: usize) -> Self {
        let (tx, _) = broadcast::channel(capacity);
        Self { tx }
    }

    /// Publishes to everyone listening. With no listener the event is simply dropped.
    pub fn publish(&self, event: Event) {
        let _ = self.tx.send(event);
    }

    pub fn subscribe(&self) -> broadcast::Receiver<Event> {
        self.tx.subscribe()
    }

    /// Collectors skip work while nobody is connected.
    pub fn has_subscribers(&self) -> bool {
        self.tx.receiver_count() > 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn events_serialize_with_their_topic_as_type() {
        let e = Event::Cpu(CpuSnapshot {
            name: "CPU".into(),
            usage: 12.5,
            cores: vec![10.0],
            temperature: None,
        });
        let v: serde_json::Value = serde_json::to_value(&e).unwrap();
        assert_eq!(v["type"], "stats.cpu");
        assert_eq!(v["usage"], 12.5);
        assert_eq!(e.topic(), "stats.cpu");
    }

    #[tokio::test]
    async fn subscribers_receive_published_events() {
        let bus = EventBus::new(8);
        assert!(!bus.has_subscribers());
        let mut rx = bus.subscribe();
        assert!(bus.has_subscribers());
        bus.publish(Event::Cpu(CpuSnapshot {
            name: "CPU".into(),
            usage: 1.0,
            cores: vec![],
            temperature: None,
        }));
        assert_eq!(rx.recv().await.unwrap().topic(), "stats.cpu");
    }
}
