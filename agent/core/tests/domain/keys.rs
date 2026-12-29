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
