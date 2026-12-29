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
