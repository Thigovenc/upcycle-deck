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
pub mod tests {
    use super::*;
    use crate::application::config::tests::service as config_service;
    use crate::domain::media::{Track, Volume};

    /// Plays "Song 1", "Song 2" and so on. Only the first has a picture.
    struct FakePlayer {
        song: u8,
        playing: bool,
        volume: Volume,
    }

    impl MediaControl for FakePlayer {
        fn read(&mut self) -> MediaState {
            MediaState {
                track: Some(Track {
                    title: format!("Song {}", self.song),
                    playing: self.playing,
                    ..Track::default()
                }),
                volume: Some(self.volume.clone()),
            }
        }

        fn cover(&mut self) -> Option<Vec<u8>> {
            Some(if self.song == 1 {
                b"GIF89a".into()
            } else {
                b"text".into()
            })
        }

        fn command(&mut self, command: MediaCommand) -> anyhow::Result<()> {
            match command {
                MediaCommand::Toggle => self.playing = !self.playing,
                MediaCommand::Next => self.song += 1,
                MediaCommand::Previous => anyhow::bail!("this is the first song"),
            }
            Ok(())
        }

        fn set_volume(&mut self, level: u8) -> anyhow::Result<()> {
            self.volume.level = level;
            Ok(())
        }

        fn set_muted(&mut self, muted: bool) -> anyhow::Result<()> {
            self.volume.muted = muted;
            Ok(())
        }
    }

    pub fn service(bus: Arc<EventBus>) -> MediaService {
        let player = FakePlayer {
            song: 1,
            playing: false,
            volume: Volume {
                level: 50,
                muted: false,
            },
        };
        let service = MediaService::new(Box::new(player), Arc::new(config_service(bus.clone()).0), bus);
        service.refresh();
        service
    }

    #[test]
    fn publishes_only_what_changed() {
        let bus = Arc::new(EventBus::new(8));
        let service = service(bus.clone());
        let mut events = bus.subscribe();
        service.refresh();
        assert!(events.try_recv().is_err());

        service.command(MediaCommand::Toggle).unwrap();
        service.refresh();
        let Ok(Event::Media(state)) = events.try_recv() else {
            panic!("expected the new state");
        };
        assert!(state.track.unwrap().playing);
        service.set_volume(200).unwrap();
        let Ok(Event::Media(state)) = events.try_recv() else {
            panic!("expected the new volume");
        };
        assert_eq!(state.volume.unwrap().level, 100);
    }

    #[test]
    fn the_cover_goes_away_with_its_song() {
        let service = service(Arc::new(EventBus::new(8)));
        let first = service.cover().unwrap();
        assert_eq!(first.kind, "image/gif");
        let Event::Media(state) = service.event() else { panic!() };
        assert_eq!(state.track.unwrap().cover, Some(first.id.clone()));

        service.command(MediaCommand::Next).unwrap();
        service.refresh();
        assert!(service.cover().is_none(), "text is not a picture");
    }
}
