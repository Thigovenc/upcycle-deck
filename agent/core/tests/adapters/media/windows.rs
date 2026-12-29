use super::*;

/// Computers without sound or a player are fine too, so this only checks that reading works.
#[test]
fn reads_this_computer() {
    let state = WindowsMedia::new().read();
    assert!(state.volume.is_none_or(|v| v.level <= 100));
}
