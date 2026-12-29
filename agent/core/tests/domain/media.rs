use super::*;

#[test]
fn only_accepts_pictures() {
    assert_eq!(picture_type(b"\x89PNG\r\n"), Some("image/png"));
    assert_eq!(picture_type(b"RIFF1234WEBPVP8 "), Some("image/webp"));
    assert_eq!(picture_type(b"<html><script>"), None);
    assert_eq!(picture_type(b"root:x:0:0"), None);
    assert_eq!(picture_type(b""), None);
}
