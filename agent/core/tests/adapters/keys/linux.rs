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
