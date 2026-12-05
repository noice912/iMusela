use app_core::media::{artist_and_album, SourceApp};

#[test]
fn apple_music_gives_the_artist_and_album_as_one_line() {
    // Apple Music for Windows leaves the album empty and writes "artist — album".
    assert_eq!(
        artist_and_album(&SourceApp::AppleMusic, "Avicii — True (Bonus Edition)", ""),
        ("Avicii".to_string(), "True (Bonus Edition)".to_string())
    );
    // An album with a dash of its own keeps it.
    assert_eq!(
        artist_and_album(&SourceApp::AppleMusic, "Kanye West — OUT OF MY MIND — Single", ""),
        ("Kanye West".to_string(), "OUT OF MY MIND — Single".to_string())
    );
}

#[test]
fn what_needs_no_splitting_is_left_as_it_is() {
    let same = |app: &SourceApp, artist: &str, album: &str| {
        assert_eq!(artist_and_album(app, artist, album), (artist.to_string(), album.to_string()));
    };
    // An album already given.
    same(&SourceApp::AppleMusic, "Avicii — Live", "True");
    // No dash.
    same(&SourceApp::AppleMusic, "Avicii", "");
    // Other players write their own names.
    same(&SourceApp::Spotify, "Avicii — True", "");
    // Nothing before or after the dash.
    same(&SourceApp::AppleMusic, " — True", "");
    same(&SourceApp::AppleMusic, "Avicii — ", "");
}
