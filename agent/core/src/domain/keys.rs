use std::fmt;

/// Keys besides the letters, the digits and F1 to F24. Punctuation is left out: where it is, and what it
/// takes to type it, changes with the keyboard.
pub const NAMED_KEYS: [&str; 16] = [
    "Enter",
    "Escape",
    "Tab",
    "Space",
    "Backspace",
    "Delete",
    "Insert",
    "Home",
    "End",
    "PageUp",
    "PageDown",
    "Up",
    "Down",
    "Left",
    "Right",
    "PrintScreen",
];

/// A key with the ones held down meanwhile, written as `Ctrl+Shift+M`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Keys {
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    /// The Windows key, called Super on Linux.
    pub win: bool,
    pub key: Key,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Key {
    /// `A` to `Z` or `0` to `9`.
    Char(char),
    /// From 1 to 24.
    F(u8),
    /// One of [`NAMED_KEYS`].
    Named(&'static str),
}

impl Default for Key {
    fn default() -> Self {
        Key::Named(NAMED_KEYS[0])
    }
}

impl Keys {
    /// `None` if it is not exactly one known key, with any of Ctrl, Alt, Shift and Win before it.
    pub fn parse(text: &str) -> Option<Self> {
        let mut parts: Vec<&str> = text.split('+').map(str::trim).collect();
        let mut keys = Keys {
            key: Key::parse(parts.pop()?)?,
            ..Keys::default()
        };
        for part in parts {
            let held = match part.to_ascii_lowercase().as_str() {
                "ctrl" => &mut keys.ctrl,
                "alt" => &mut keys.alt,
                "shift" => &mut keys.shift,
                "win" => &mut keys.win,
                _ => return None,
            };
            if std::mem::replace(held, true) {
                return None;
            }
        }
        Some(keys)
    }
}

impl Key {
    fn parse(text: &str) -> Option<Self> {
        let mut chars = text.chars();
        if let (Some(only), None) = (chars.next(), chars.next()) {
            return only
                .is_ascii_alphanumeric()
                .then(|| Key::Char(only.to_ascii_uppercase()));
        }
        if let Some(name) = NAMED_KEYS.iter().find(|name| name.eq_ignore_ascii_case(text)) {
            return Some(Key::Named(name));
        }
        let number = text.strip_prefix(['F', 'f'])?.parse().ok()?;
        (1..=24).contains(&number).then_some(Key::F(number))
    }
}

impl fmt::Display for Keys {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let held = [
            (self.ctrl, "Ctrl"),
            (self.alt, "Alt"),
            (self.shift, "Shift"),
            (self.win, "Win"),
        ];
        for (_, name) in held.iter().filter(|(down, _)| *down) {
            write!(f, "{name}+")?;
        }
        match self.key {
            Key::Char(c) => write!(f, "{c}"),
            Key::F(number) => write!(f, "F{number}"),
            Key::Named(name) => f.write_str(name),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_and_writes_shortcuts() {
        for text in [
            "Ctrl+Shift+M",
            "F13",
            "Alt+F4",
            "Win+D",
            "Ctrl+Alt+Shift+Win+0",
            "PageUp",
        ] {
            assert_eq!(Keys::parse(text).unwrap().to_string(), text);
        }
        assert_eq!(
            Keys::parse(" shift + ctrl + pageup ").unwrap().to_string(),
            "Ctrl+Shift+PageUp"
        );
    }

    #[test]
    fn refuses_what_is_not_a_shortcut() {
        for text in [
            "",
            "Ctrl",
            "Ctrl+",
            "+M",
            "M+Ctrl",
            "Ctrl+Ctrl+M",
            "F0",
            "F25",
            "F+1",
            "Ctrl+M+N",
            "ç",
            "Ctrl+;",
            "calc.exe",
        ] {
            assert_eq!(Keys::parse(text), None, "{text}");
        }
    }
}
