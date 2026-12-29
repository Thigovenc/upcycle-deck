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
