use serde::{Deserialize, Serialize};

/// What the computer is playing and how loud.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct MediaState {
    /// `None` when no player is open.
    pub track: Option<Track>,
    /// `None` when there is nothing to play sound on.
    pub volume: Option<Volume>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Track {
    pub title: String,
    pub artist: String,
    pub playing: bool,
    pub can_next: bool,
    pub can_previous: bool,
    /// Changes with the picture, so panels know when to ask for it. `None` when there is none.
    pub cover: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Volume {
    /// 0 to 100.
    pub level: u8,
    pub muted: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MediaCommand {
    /// Plays or pauses.
    Toggle,
    Next,
    Previous,
}

/// The type of a picture by its first bytes. Players hand over files of any kind, and only pictures
/// may reach a panel.
pub fn picture_type(bytes: &[u8]) -> Option<&'static str> {
    match bytes {
        [0xFF, 0xD8, 0xFF, ..] => Some("image/jpeg"),
        [0x89, b'P', b'N', b'G', ..] => Some("image/png"),
        [b'R', b'I', b'F', b'F', _, _, _, _, b'W', b'E', b'B', b'P', ..] => Some("image/webp"),
        [b'G', b'I', b'F', b'8', ..] => Some("image/gif"),
        [b'B', b'M', ..] => Some("image/bmp"),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_accepts_pictures() {
        assert_eq!(picture_type(b"\x89PNG\r\n"), Some("image/png"));
        assert_eq!(picture_type(b"RIFF1234WEBPVP8 "), Some("image/webp"));
        assert_eq!(picture_type(b"<html><script>"), None);
        assert_eq!(picture_type(b"root:x:0:0"), None);
        assert_eq!(picture_type(b""), None);
    }
}
