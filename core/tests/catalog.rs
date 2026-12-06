use app_core::catalog::{
    album_id_from_json, album_songs_from_json, albums_from_json, arrange, bigger_cover, lead_artist, songs_from_json,
    Album, FoundSong,
};

const ART: &str = "https://is1-ssl.mzstatic.com/image/thumb/Music115/v4/e8/43/5f/cover.jpg/100x100bb.jpg";

fn entry(artist: &str, title: &str, year: &str) -> String {
    format!(
        r#"{{"wrapperType":"collection","collectionType":"Album","artistName":"{artist}",
            "collectionName":"{title}","releaseDate":"{year}-05-17T07:00:00Z",
            "artworkUrl100":"{ART}","trackCount":12}}"#
    )
}

fn answer(entries: &[String]) -> String {
    format!(r#"{{"resultCount":{},"results":[{}]}}"#, entries.len(), entries.join(","))
}

fn titles(albums: &[Album]) -> Vec<&str> {
    albums.iter().map(|album| album.title.as_str()).collect()
}

fn album(title: &str, year: u16) -> Album {
    Album { title: title.into(), year: Some(year), cover_url: ART.into() }
}

#[test]
fn an_album_is_read_with_its_title_year_and_cover() {
    let found = albums_from_json(&answer(&[entry("Daft Punk", "Discovery", "2001")]), "Daft Punk");
    assert_eq!(found, vec![album("Discovery", 2001)]);
}

#[test]
fn only_the_artists_own_albums_are_kept() {
    let body = answer(&[
        entry("Daft Punk", "Discovery", "2001"),
        entry("Rockabye Baby!", "Lullaby Renditions of Daft Punk", "2025"),
        entry("LCD Soundsystem", "Daft Punk Is Playing at My House", "2005"),
        entry("DAFT PUNK", "Homework", "1997"),
    ]);
    assert_eq!(titles(&albums_from_json(&body, "daft punk")), ["Discovery", "Homework"]);
}

#[test]
fn the_artists_name_is_compared_without_case_or_punctuation() {
    let body = answer(&[entry("Guns N' Roses", "Appetite for Destruction", "1987")]);
    assert_eq!(albums_from_json(&body, "Guns N\u{2019} Roses").len(), 1);
    assert_eq!(albums_from_json(&body, "GUNS N ROSES").len(), 1);
}

#[test]
fn singles_and_eps_are_left_out() {
    let body = answer(&[
        entry("Daft Punk", "One More Time - Single", "2000"),
        entry("Daft Punk", "Burnin' - EP", "1997"),
        entry("Daft Punk", "Human After All", "2005"),
    ]);
    assert_eq!(titles(&albums_from_json(&body, "Daft Punk")), ["Human After All"]);
}

#[test]
fn editions_of_one_album_are_shown_once_under_the_plainest_name() {
    let body = answer(&[
        entry("Daft Punk", "Random Access Memories (10th Anniversary Edition)", "2023"),
        entry("Daft Punk", "Random Access Memories", "2013"),
        entry("Daft Punk", "Random Access Memories (Drumless Edition)", "2023"),
        entry("Daft Punk", "Homework [Remastered]", "1997"),
    ]);
    assert_eq!(
        albums_from_json(&body, "Daft Punk"),
        vec![album("Random Access Memories", 2013), album("Homework [Remastered]", 1997)]
    );
}

#[test]
fn an_edition_named_after_a_dash_is_the_same_album_too() {
    let body = answer(&[
        entry("Daft Punk", "TRON: Legacy - The Complete Edition (Original Motion Picture Soundtrack)", "2020"),
        entry("Daft Punk", "TRON: Legacy (Original Motion Picture Soundtrack)", "2010"),
        entry("Daft Punk", "TRON: Legacy Reconfigured", "2011"),
    ]);
    assert_eq!(
        albums_from_json(&body, "Daft Punk"),
        vec![
            album("TRON: Legacy (Original Motion Picture Soundtrack)", 2010),
            album("TRON: Legacy Reconfigured", 2011)
        ]
    );
}

#[test]
fn a_dash_that_is_part_of_the_name_does_not_join_two_albums() {
    let body = answer(&[
        entry("Artist", "Night - Day", "2001"),
        entry("Artist", "Night - Dusk", "2002"),
    ]);
    assert_eq!(albums_from_json(&body, "Artist").len(), 2);
}

#[test]
fn an_answer_that_is_not_what_was_expected_gives_no_albums() {
    assert!(albums_from_json("", "Daft Punk").is_empty());
    assert!(albums_from_json("<html>busy</html>", "Daft Punk").is_empty());
    assert!(albums_from_json(r#"{"results":"none"}"#, "Daft Punk").is_empty());
    assert!(albums_from_json(r#"{"results":[{"artistName":"Daft Punk"}, 7, null]}"#, "Daft Punk").is_empty());
    assert!(albums_from_json(&answer(&[entry("Daft Punk", "Discovery", "2001")]), "").is_empty());
}

#[test]
fn an_album_without_a_year_is_still_an_album() {
    let body = r#"{"results":[{"artistName":"A","collectionName":"B","artworkUrl100":"https://is1-ssl.mzstatic.com/x/100x100bb.jpg"}]}"#;
    let found = albums_from_json(body, "A");
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].year, None);
}

#[test]
fn a_cover_from_anywhere_but_apples_picture_servers_is_refused() {
    for cover in [
        "http://is1-ssl.mzstatic.com/x/100x100bb.jpg",
        "https://example.com/x/100x100bb.jpg",
        "https://mzstatic.com.example.com/x/100x100bb.jpg",
        "https://evil.example/?https://is1-ssl.mzstatic.com/",
        "file:///C:/Windows/win.ini",
        "",
    ] {
        let body = format!(
            r#"{{"results":[{{"artistName":"A","collectionName":"B","artworkUrl100":"{cover}"}}]}}"#
        );
        assert!(albums_from_json(&body, "A").is_empty(), "{cover}");
    }
}

#[test]
fn very_long_answers_are_cut_down_to_size() {
    let long_title = "x".repeat(5_000);
    let mut entries: Vec<String> =
        (0..500).map(|n| entry("A", &format!("Album number {n}"), "2000")).collect();
    entries.push(entry("A", &long_title, "2001"));
    let found = albums_from_json(&answer(&entries), "A");
    assert!(found.len() <= 100, "{}", found.len());
    assert!(found.iter().all(|album| album.title.chars().count() <= 200));
}

#[test]
fn the_cover_address_is_rewritten_to_the_size_wanted() {
    assert_eq!(
        bigger_cover(ART, 400),
        "https://is1-ssl.mzstatic.com/image/thumb/Music115/v4/e8/43/5f/cover.jpg/400x400bb.jpg"
    );
    // An address in a shape that is not known is left alone.
    assert_eq!(bigger_cover("https://is1-ssl.mzstatic.com/a/b.png", 400), "https://is1-ssl.mzstatic.com/a/b.png");
}

#[test]
fn albums_are_put_in_order_of_year_with_the_current_one_pointed_out() {
    let albums = vec![album("C", 2013), album("A", 1997), album("B", 2001)];
    let (arranged, current) = arrange(albums, "b", 7);
    assert_eq!(titles(&arranged), ["A", "B", "C"]);
    assert_eq!(current, Some(1));
}

#[test]
fn the_current_album_is_found_whatever_its_edition() {
    let albums = vec![album("Random Access Memories", 2013), album("Discovery", 2001)];
    let (_, current) = arrange(albums, "Random Access Memories (10th Anniversary Edition)", 7);
    assert_eq!(current, Some(1));
}

#[test]
fn no_more_than_asked_for_and_the_current_one_stays_in() {
    let albums: Vec<Album> = (0..12).map(|n| album(&format!("Album {n}"), 2000 + n)).collect();
    let (arranged, current) = arrange(albums.clone(), "Album 0", 5);
    assert_eq!(titles(&arranged), ["Album 0", "Album 1", "Album 2", "Album 3", "Album 4"]);
    assert_eq!(current, Some(0));

    let (arranged, current) = arrange(albums.clone(), "Album 11", 5);
    assert_eq!(titles(&arranged), ["Album 7", "Album 8", "Album 9", "Album 10", "Album 11"]);
    assert_eq!(current, Some(4));

    let (arranged, current) = arrange(albums, "Album 6", 5);
    assert_eq!(titles(&arranged), ["Album 4", "Album 5", "Album 6", "Album 7", "Album 8"]);
    assert_eq!(current, Some(2));
}

#[test]
fn without_a_current_album_the_newest_are_shown() {
    let albums: Vec<Album> = (0..12).map(|n| album(&format!("Album {n}"), 2000 + n)).collect();
    let (arranged, current) = arrange(albums, "Something else", 3);
    assert_eq!(titles(&arranged), ["Album 9", "Album 10", "Album 11"]);
    assert_eq!(current, None);
    assert_eq!(arrange(Vec::new(), "x", 3), (Vec::new(), None));
}

#[test]
fn albums_without_a_year_go_last() {
    let unknown = Album { title: "Unknown".into(), year: None, cover_url: ART.into() };
    let (arranged, _) = arrange(vec![unknown, album("Old", 1990)], "", 7);
    assert_eq!(titles(&arranged), ["Old", "Unknown"]);
}

#[test]
fn the_first_artist_of_a_credit_is_the_one_looked_up() {
    assert_eq!(lead_artist("Daft Punk"), "Daft Punk");
    assert_eq!(lead_artist("Daft Punk, Pharrell Williams, Nile Rodgers"), "Daft Punk");
    assert_eq!(lead_artist("Daft Punk feat. Pharrell Williams"), "Daft Punk");
    assert_eq!(lead_artist("Daft Punk ft. Pharrell Williams"), "Daft Punk");
    assert_eq!(lead_artist("Daft Punk Featuring Pharrell Williams"), "Daft Punk");
    // A band's own name may hold an "and".
    assert_eq!(lead_artist("Simon & Garfunkel"), "Simon & Garfunkel");
    assert_eq!(lead_artist("Florence + the Machine"), "Florence + the Machine");
    assert_eq!(lead_artist("  "), "");
}

// ---- Songs, for the search ----

const PAGE: &str = "https://music.apple.com/us/album/one-more-time/697194953?i=697195462&uo=4";

fn song_entry(title: &str, page: &str, art: &str) -> String {
    format!(
        r#"{{"wrapperType":"track","kind":"song","artistName":"Daft Punk","trackName":"{title}",
            "collectionName":"Discovery","trackViewUrl":"{page}","artworkUrl100":"{art}"}}"#
    )
}

#[test]
fn a_song_is_read_with_its_names_page_and_cover() {
    let found = songs_from_json(&answer(&[song_entry("One More Time", PAGE, ART)]));
    assert_eq!(
        found,
        vec![FoundSong {
            title: "One More Time".into(),
            artist: "Daft Punk".into(),
            album: "Discovery".into(),
            page: PAGE.into(),
            cover_url: ART.into(),
            spotify_id: None,
            explicit: false,
        }]
    );
}

#[test]
fn a_song_whose_page_is_somewhere_else_is_dropped() {
    let entries = [
        song_entry("Elsewhere", "https://music.apple.com.evil.example/us/album/x/1?i=2", ART),
        song_entry("Plain", "http://music.apple.com/us/album/x/1?i=2", ART),
        song_entry("Script", "javascript:alert(1)", ART),
        song_entry("Spaced", "https://music.apple.com/us/album/x y/1", ART),
        song_entry("Good", PAGE, ART),
    ];
    let found = songs_from_json(&answer(&entries));
    assert_eq!(found.iter().map(|song| song.title.as_str()).collect::<Vec<_>>(), vec!["Good"]);
}

#[test]
fn a_cover_from_somewhere_else_is_left_out_but_the_song_stays() {
    let found = songs_from_json(&answer(&[song_entry("One", PAGE, "https://example.com/a.jpg")]));
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].cover_url, "");
}

#[test]
fn at_most_twenty_five_songs_are_taken_and_things_that_are_not_songs_are_skipped() {
    let mut entries: Vec<String> =
        (0..40).map(|n| song_entry(&format!("Song {n}"), PAGE, ART)).collect();
    entries.insert(0, entry("Daft Punk", "Discovery", "2001"));
    entries.insert(1, song_entry("", PAGE, ART));
    let found = songs_from_json(&answer(&entries));
    assert_eq!(found.len(), 25);
    assert_eq!(found[0].title, "Song 0");
}

#[test]
fn a_broken_answer_gives_no_songs() {
    assert!(songs_from_json("").is_empty());
    assert!(songs_from_json("{\"results\": 5}").is_empty());
    assert!(songs_from_json("<html>").is_empty());
}

#[test]
fn a_song_marked_explicit_is_read_as_explicit() {
    let marked = song_entry("Clean", PAGE, ART).replacen('{', r#"{"trackExplicitness":"explicit","#, 1);
    let cleaned = song_entry("Clean", PAGE, ART).replacen('{', r#"{"trackExplicitness":"cleaned","#, 1);
    assert!(songs_from_json(&answer(&[marked]))[0].explicit);
    assert!(!songs_from_json(&answer(&[cleaned]))[0].explicit);
}

fn album_entry(artist: &str, title: &str, id: u64) -> String {
    format!(
        r#"{{"wrapperType":"collection","collectionType":"Album","artistName":"{artist}",
            "collectionName":"{title}","collectionId":{id},"artworkUrl100":"{ART}"}}"#
    )
}

#[test]
fn an_album_is_found_by_its_artist_and_title() {
    let body = answer(&[
        album_entry("Daft Punk Tribute Band", "Discovery", 1),
        album_entry("Daft Punk", "Homework", 2),
        album_entry("Daft Punk", "Discovery", 3),
    ]);
    assert_eq!(album_id_from_json(&body, "Daft Punk", "Discovery"), Some(3));
    assert_eq!(album_id_from_json(&body, "daft punk", "DISCOVERY"), Some(3));
}

#[test]
fn the_album_named_exactly_wins_over_an_edition_of_it() {
    let body = answer(&[
        album_entry("Daft Punk", "Discovery (Deluxe Edition)", 4),
        album_entry("Daft Punk", "Discovery", 3),
    ]);
    assert_eq!(album_id_from_json(&body, "Daft Punk", "Discovery"), Some(3));
    let only_deluxe = answer(&[album_entry("Daft Punk", "Discovery (Deluxe Edition)", 4)]);
    assert_eq!(album_id_from_json(&only_deluxe, "Daft Punk", "Discovery"), Some(4));
}

#[test]
fn an_album_not_in_the_answer_is_not_found() {
    let body = answer(&[album_entry("Daft Punk", "Homework", 2)]);
    assert_eq!(album_id_from_json(&body, "Daft Punk", "Discovery"), None);
    assert_eq!(album_id_from_json("not json", "Daft Punk", "Discovery"), None);
    assert_eq!(album_id_from_json(&body, "", "Homework"), None);
}

fn track(title: &str, disc: u32, number: u32) -> String {
    format!(
        r#"{{"wrapperType":"track","kind":"song","artistName":"Daft Punk","trackName":"{title}",
            "collectionName":"Discovery","trackViewUrl":"{PAGE}","artworkUrl100":"{ART}",
            "discNumber":{disc},"trackNumber":{number}}}"#
    )
}

#[test]
fn an_albums_songs_come_in_its_own_order_by_disc_then_track() {
    let body = answer(&[
        album_entry("Daft Punk", "Discovery", 3),
        track("Digital Love", 1, 3),
        track("Too Long", 2, 1),
        track("One More Time", 1, 1),
        track("Aerodynamic", 1, 2),
    ]);
    let titles: Vec<String> = album_songs_from_json(&body).into_iter().map(|song| song.title).collect();
    assert_eq!(titles, ["One More Time", "Aerodynamic", "Digital Love", "Too Long"]);
}

#[test]
fn a_long_album_keeps_more_songs_than_a_search() {
    let tracks: Vec<String> = (1..=40).map(|number| track(&format!("Song {number}"), 1, number)).collect();
    assert_eq!(album_songs_from_json(&answer(&tracks)).len(), 40);
    assert_eq!(songs_from_json(&answer(&tracks)).len(), 25);
}
