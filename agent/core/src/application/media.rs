use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use crate::application::config::ConfigService;
use crate::bus::{Event, EventBus};
use crate::domain::media::{MediaCommand, MediaState, picture_type};
use crate::ports::MediaControl;

const EVERY: Duration = Duration::from_secs(1);
/// Players may hand over the picture a moment after the title, so it is read this many times.
const COVER_READS: u8 = 3;

pub struct Cover {
    pub kind: &'static str,
    pub bytes: Vec<u8>,
    id: String,
}

/// What is playing on this computer, its controls and the volume.
pub struct MediaService {
    player: Mutex<Player>,
    configs: Arc<ConfigService>,
    bus: Arc<EventBus>,
}

struct Player {
    control: Box<dyn MediaControl>,
    last: MediaState,
    cover: Option<Arc<Cover>>,
    cover_reads: u8,
}

impl MediaService {
    pub fn new(control: Box<dyn MediaControl>, configs: Arc<ConfigService>, bus: Arc<EventBus>) -> Self {
        Self {
            player: Mutex::new(Player {
                control,
                last: MediaState::default(),
                cover: None,
                cover_reads: 0,
            }),
            configs,
            bus,
        }
    }

    /// Looks at the player every second while a phone is connected and a page has the widget, and
    /// publishes what changed. Never returns.
    pub async fn run(self: Arc<Self>) {
        let mut ticker = tokio::time::interval(EVERY);
        ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
        loop {
            ticker.tick().await;
            if self.bus.has_subscribers() && self.configs.shows("media") {
                let service = self.clone();
                let _ = tokio::task::spawn_blocking(move || service.refresh()).await;
            }
        }
    }

    pub fn event(&self) -> Event {
        Event::Media(self.player.lock().unwrap().last.clone())
    }

    pub fn cover(&self) -> Option<Arc<Cover>> {
        self.player.lock().unwrap().cover.clone()
    }

    pub fn command(&self, command: MediaCommand) -> anyhow::Result<()> {
        self.player.lock().unwrap().control.command(command)
    }

    pub fn set_volume(&self, level: u8) -> anyhow::Result<()> {
        self.player.lock().unwrap().control.set_volume(level.min(100))?;
        self.refresh();
        Ok(())
    }

    pub fn set_muted(&self, muted: bool) -> anyhow::Result<()> {
        self.player.lock().unwrap().control.set_muted(muted)?;
        self.refresh();
        Ok(())
    }

    fn refresh(&self) {
        let mut player = self.player.lock().unwrap();
        if player.look() {
            self.bus.publish(Event::Media(player.last.clone()));
        }
    }
}

impl Player {
    /// Returns whether anything changed.
    fn look(&mut self) -> bool {
        let mut now = self.control.read();
        let name = |state: &MediaState| state.track.as_ref().map(|t| (t.title.clone(), t.artist.clone()));
        if name(&now) != name(&self.last) {
            self.cover = None;
            self.cover_reads = 0;
        }
        if let Some(track) = &mut now.track {
            if self.cover_reads < COVER_READS {
                self.cover_reads += 1;
                self.cover = self.control.cover().and_then(cover);
            }
            track.cover = self.cover.as_ref().map(|c| c.id.clone());
        }
        let changed = now != self.last;
        self.last = now;
        changed
    }
}

fn cover(bytes: Vec<u8>) -> Option<Arc<Cover>> {
    let kind = picture_type(&bytes)?;
    let mut hasher = DefaultHasher::new();
    bytes.hash(&mut hasher);
    let id = format!("{:016x}", hasher.finish());
    Some(Arc::new(Cover { kind, bytes, id }))
}

#[cfg(test)]
#[path = "../../tests/application/media.rs"]
pub mod tests;
