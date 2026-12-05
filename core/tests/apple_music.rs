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

#[test]
fn a_songs_row_on_an_apple_music_page_is_known_by_its_title() {
    use app_core::open::is_apple_music_row;
    for (row, title) in [
        ("Track 4 CAUTION Explicit 2 minutes, 5 seconds", "CAUTION"),
        ("Track 5 SEASIDE (feat. iann dior) Explicit 2 minutes, 12 seconds", "SEASIDE (feat. iann dior)"),
        ("Track 12 LOT OF ME 2 minutes, 4 seconds", "LOT OF ME"),
        ("Track 1 Hey Brother 4 minutes, 15 seconds", "hey brother"),
        ("Track 3 Bally", "Bally"),
    ] {
        assert!(is_apple_music_row(row, title), "{row} / {title}");
    }
    for (row, title) in [
        // Another song whose name starts the same.
        ("Track 6 NO DISCUSSION Explicit 1 minute, 46 seconds", "NO"),
        ("Track 12 LOT OF ME 2 minutes, 4 seconds", "LOT"),
        ("Track 2 Song 2 4 minutes, 1 second", "Song"),
        ("Track 2 CAUTION Explicit Version 2 minutes", "CAUTION"),
        // Not a song's row.
        ("FRESH (Deluxe) Lil Baby Explicit", "FRESH (Deluxe)"),
        ("Track 4 CAUTION Explicit 2 minutes, 5 seconds", ""),
        ("Track CAUTION", "CAUTION"),
    ] {
        assert!(!is_apple_music_row(row, title), "{row} / {title}");
    }
}
