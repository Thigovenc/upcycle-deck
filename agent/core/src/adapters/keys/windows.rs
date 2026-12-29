use windows::Win32::UI::Input::KeyboardAndMouse::{
    INPUT, INPUT_0, INPUT_KEYBOARD, KEYBD_EVENT_FLAGS, KEYBDINPUT, KEYEVENTF_EXTENDEDKEY, KEYEVENTF_KEYUP,
    MAPVK_VK_TO_VSC, MapVirtualKeyW, SendInput, VIRTUAL_KEY,
};

use crate::domain::keys::{Key, Keys};

const SHIFT: u16 = 0x10;
const CTRL: u16 = 0x11;
const ALT: u16 = 0x12;
const WIN: u16 = 0x5B;

pub fn press(keys: &Keys) -> Result<(), String> {
    // Sent by a program, these two do nothing, and Windows doesn't say so.
    if matches!(keys.to_string().as_str(), "Win+L" | "Ctrl+Alt+Delete") {
        return Err(format!("Windows doesn't let programs press {keys}"));
    }
    let events: Vec<INPUT> = sequence(keys).into_iter().map(|(key, up)| input(key, up)).collect();
    // All in one call, so what the person types meanwhile can't end up in the middle.
    let sent = unsafe { SendInput(&events, size_of::<INPUT>() as i32) };
    if sent as usize != events.len() {
        return Err("Windows blocked it".into());
    }
    Ok(())
}

/// Every key down and then up in the opposite order. `true` is up.
fn sequence(keys: &Keys) -> Vec<(u16, bool)> {
    let held = [(keys.ctrl, CTRL), (keys.alt, ALT), (keys.shift, SHIFT), (keys.win, WIN)];
    let mut codes: Vec<u16> = held.iter().filter(|(down, _)| *down).map(|(_, code)| *code).collect();
    codes.push(code(keys.key));
    let down = codes.iter().map(|code| (*code, false));
    let up = codes.iter().rev().map(|code| (*code, true));
    down.chain(up).collect()
}

/// The virtual-key code. Letters and digits are their own ASCII codes.
fn code(key: Key) -> u16 {
    match key {
        Key::Char(c) => c as u16,
        Key::F(number) => 0x6F + u16::from(number),
        Key::Named(name) => match name {
            "Backspace" => 0x08,
            "Tab" => 0x09,
            "Enter" => 0x0D,
            "Escape" => 0x1B,
            "Space" => 0x20,
            "PageUp" => 0x21,
            "PageDown" => 0x22,
            "End" => 0x23,
            "Home" => 0x24,
            "Left" => 0x25,
            "Up" => 0x26,
            "Right" => 0x27,
            "Down" => 0x28,
            "PrintScreen" => 0x2C,
            "Insert" => 0x2D,
            "Delete" => 0x2E,
            _ => unreachable!("every named key has a code"),
        },
    }
}

fn input(key: u16, up: bool) -> INPUT {
    let mut flags = KEYBD_EVENT_FLAGS(0);
    if up {
        flags |= KEYEVENTF_KEYUP;
    }
    // Without this, the arrows and their neighbors are the ones of the numeric keypad.
    if matches!(key, 0x21..=0x28 | 0x2C..=0x2E | WIN) {
        flags |= KEYEVENTF_EXTENDEDKEY;
    }
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: VIRTUAL_KEY(key),
                // Games read the position of the key and not its code.
                wScan: unsafe { MapVirtualKeyW(u32::from(key), MAPVK_VK_TO_VSC) } as u16,
                dwFlags: flags,
                time: 0,
                dwExtraInfo: 0,
            },
        },
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;
    use crate::domain::keys::NAMED_KEYS;

    #[test]
    fn lets_go_of_every_key() {
        let keys = Keys::parse("Ctrl+Shift+M").unwrap();
        let m = u16::from(b'M');
        let expected = [
            (CTRL, false),
            (SHIFT, false),
            (m, false),
            (m, true),
            (SHIFT, true),
            (CTRL, true),
        ];
        assert_eq!(sequence(&keys), expected);
    }

    #[test]
    fn every_key_has_its_own_code() {
        let codes: HashSet<u16> = NAMED_KEYS.iter().map(|name| code(Key::Named(name))).collect();
        assert_eq!(codes.len(), NAMED_KEYS.len());
        assert_eq!((code(Key::F(1)), code(Key::F(24))), (0x70, 0x87));
    }

    #[test]
    fn says_what_windows_keeps_for_itself() {
        for text in ["Win+L", "Ctrl+Alt+Delete"] {
            assert!(press(&Keys::parse(text).unwrap()).unwrap_err().contains(text));
        }
    }
}
