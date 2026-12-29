//! Presses keys through `xdotool`, which on Wayland only reaches programs that still use X11.
//! macOS uses this too, where it doesn't exist.

use std::io::ErrorKind;
use std::process::Command;

use crate::domain::keys::{Key, Keys};

pub fn press(keys: &Keys) -> Result<(), String> {
    let output = Command::new("xdotool")
        .args(["key", "--clearmodifiers", &name(keys)])
        .output();
    match output {
        Ok(output) if output.status.success() => Ok(()),
        Ok(output) => Err(format!("xdotool failed ({})", output.status)),
        Err(err) if err.kind() == ErrorKind::NotFound => Err("this PC needs xdotool to press keys".into()),
        Err(err) => Err(format!("could not run xdotool ({err})")),
    }
}

/// The shortcut as X11 names it, for example `ctrl+shift+m`.
fn name(keys: &Keys) -> String {
    let held = [
        (keys.ctrl, "ctrl+"),
        (keys.alt, "alt+"),
        (keys.shift, "shift+"),
        (keys.win, "super+"),
    ];
    let mut name: String = held.iter().filter(|(down, _)| *down).map(|(_, name)| *name).collect();
    name += &match keys.key {
        Key::Char(c) => c.to_ascii_lowercase().to_string(),
        Key::F(number) => format!("F{number}"),
        Key::Named("Enter") => "Return".into(),
        Key::Named("Space") => "space".into(),
        Key::Named("Backspace") => "BackSpace".into(),
        Key::Named("PageUp") => "Prior".into(),
        Key::Named("PageDown") => "Next".into(),
        Key::Named("PrintScreen") => "Print".into(),
        Key::Named(name) => name.into(),
    };
    name
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uses_the_names_of_x11() {
        for (text, expected) in [
            ("Ctrl+Shift+M", "ctrl+shift+m"),
            ("Win+PageUp", "super+Prior"),
            ("Alt+F4", "alt+F4"),
            ("Escape", "Escape"),
        ] {
            assert_eq!(name(&Keys::parse(text).unwrap()), expected);
        }
    }
}
