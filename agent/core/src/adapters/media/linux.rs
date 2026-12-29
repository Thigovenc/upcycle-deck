//! Players through `playerctl` and the volume through `wpctl`, which comes with PipeWire. Without one of
//! them its part of the widget stays empty. macOS uses this too, where neither exists.

use std::path::PathBuf;
use std::process::Command;

use anyhow::{Context, ensure};

use super::LARGEST_COVER;
use crate::domain::media::{MediaCommand, MediaState, Track, Volume};
use crate::ports::MediaControl;

const OUTPUT: &str = "@DEFAULT_AUDIO_SINK@";
/// The title goes last: it is the one that may have a tab in it.
const FORMAT: &str = "{{playerInstance}}\t{{status}}\t{{mpris:artUrl}}\t{{artist}}\t{{title}}";

#[derive(Default)]
pub struct LinuxMedia {
    player: Option<Player>,
}

#[derive(Debug, Clone, PartialEq)]
struct Player {
    id: String,
    playing: bool,
    art: String,
    artist: String,
    title: String,
}

impl LinuxMedia {
    pub fn new() -> Self {
        Self::default()
    }
}

fn run(program: &str, args: &[&str]) -> anyhow::Result<String> {
    // Without a language, numbers have a point and not a comma.
    let output = Command::new(program).args(args).env("LC_ALL", "C.UTF-8").output();
    let output = output.with_context(|| format!("could not run {program}"))?;
    ensure!(output.status.success(), "{program} failed");
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

/// The one that is playing, or else the first.
fn current_player(listed: &str) -> Option<Player> {
    let players: Vec<_> = listed.lines().filter_map(parse_player).collect();
    players.iter().find(|p| p.playing).or(players.first()).cloned()
}

fn parse_player(line: &str) -> Option<Player> {
    let mut parts = line.splitn(5, '\t').map(str::to_string);
    Some(Player {
        id: parts.next()?,
        playing: parts.next()? == "Playing",
        art: parts.next()?,
        artist: parts.next()?,
        title: parts.next()?,
    })
}

/// `Volume: 0.45 [MUTED]`
fn parse_volume(text: &str) -> Option<Volume> {
    let level: f32 = text.split_whitespace().nth(1)?.parse().ok()?;
    Some(Volume {
        // It can go above 100%, to amplify.
        level: (level * 100.0).round().clamp(0.0, 100.0) as u8,
        muted: text.contains("[MUTED]"),
    })
}

/// Pictures on the web are left out: asking for them would tell a server what is playing here.
fn picture_file(art: &str) -> Option<PathBuf> {
    let path = art.strip_prefix("file://")?;
    let mut bytes = Vec::new();
    let mut rest = path.as_bytes();
    while let Some((&first, after)) = rest.split_first() {
        let hex = (first == b'%').then(|| after.get(..2)).flatten();
        let code = hex.and_then(|h| u8::from_str_radix(std::str::from_utf8(h).ok()?, 16).ok());
        bytes.push(code.unwrap_or(first));
        rest = if code.is_some() { &after[2..] } else { after };
    }
    Some(String::from_utf8(bytes).ok()?.into())
}

impl MediaControl for LinuxMedia {
    fn read(&mut self) -> MediaState {
        let listed = run("playerctl", &["--all-players", "metadata", "--format", FORMAT]);
        self.player = listed.ok().and_then(|text| current_player(&text));
        MediaState {
            track: self.player.clone().map(|player| Track {
                title: player.title,
                artist: player.artist,
                playing: player.playing,
                can_next: true,
                can_previous: true,
                cover: None,
            }),
            volume: run("wpctl", &["get-volume", OUTPUT])
                .ok()
                .and_then(|text| parse_volume(&text)),
        }
    }

    fn cover(&mut self) -> Option<Vec<u8>> {
        let file = picture_file(&self.player.as_ref()?.art)?;
        let about = std::fs::metadata(&file).ok()?;
        (about.is_file() && about.len() <= LARGEST_COVER).then(|| std::fs::read(file).ok())?
    }

    fn command(&mut self, command: MediaCommand) -> anyhow::Result<()> {
        let player = self.player.as_ref().context("nothing is playing")?;
        let command = match command {
            MediaCommand::Toggle => "play-pause",
            MediaCommand::Next => "next",
            MediaCommand::Previous => "previous",
        };
        run("playerctl", &["--player", &player.id, command]).map(drop)
    }

    fn set_volume(&mut self, level: u8) -> anyhow::Result<()> {
        run("wpctl", &["set-volume", OUTPUT, &format!("{level}%")]).map(drop)
    }

    fn set_muted(&mut self, muted: bool) -> anyhow::Result<()> {
        run("wpctl", &["set-mute", OUTPUT, if muted { "1" } else { "0" }]).map(drop)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prefers_the_player_that_is_playing() {
        let listed = "vlc\tPaused\t\t\tFilm\nfirefox.instance1\tPlaying\tfile:///tmp/a.png\tBand\tSong\twith a tab\n";
        let player = current_player(listed).unwrap();
        assert_eq!(
            (player.id.as_str(), player.artist.as_str()),
            ("firefox.instance1", "Band")
        );
        assert_eq!(player.title, "Song\twith a tab");
        assert_eq!(current_player("vlc\tPaused\t\t\tFilm\n").unwrap().title, "Film");
        assert_eq!(current_player(""), None);
    }

    #[test]
    fn reads_the_volume() {
        let volume = |level, muted| Some(Volume { level, muted });
        assert_eq!(parse_volume("Volume: 0.45\n"), volume(45, false));
        assert_eq!(parse_volume("Volume: 1.20 [MUTED]\n"), volume(100, true));
        assert_eq!(parse_volume("oops"), None);
    }

    #[test]
    fn finds_pictures_on_this_computer_only() {
        assert_eq!(
            picture_file("file:///tmp/my%20song.png"),
            Some("/tmp/my song.png".into())
        );
        assert_eq!(picture_file("file:///tmp/100%"), Some("/tmp/100%".into()));
        assert_eq!(picture_file("https://example.com/a.png"), None);
    }
}
