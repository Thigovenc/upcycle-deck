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
