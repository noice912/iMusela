use std::cell::Cell;

use app_core::media::CoverCache;

/// Reads through the cache and reports whether the cover was actually read again.
fn read(cache: &mut CoverCache, session: &str, track: &str, cover: Option<&[u8]>) -> (Option<Vec<u8>>, bool) {
    let was_read = Cell::new(false);
    let got = cache.get_or_read(session, track, || {
        was_read.set(true);
        cover.map(<[u8]>::to_vec)
    });
    (got, was_read.get())
}

#[test]
fn the_first_time_the_cover_is_read() {
    let mut cache = CoverCache::new();
    assert_eq!(read(&mut cache, "spotify", "song", Some(b"one")), (Some(b"one".to_vec()), true));
}

#[test]
fn the_same_song_again_is_not_read_again() {
    let mut cache = CoverCache::new();
    read(&mut cache, "spotify", "song", Some(b"one"));
    assert_eq!(read(&mut cache, "spotify", "song", Some(b"two")), (Some(b"one".to_vec()), false));
}

#[test]
fn another_song_is_read() {
    let mut cache = CoverCache::new();
    read(&mut cache, "spotify", "song", Some(b"one"));
    assert_eq!(read(&mut cache, "spotify", "next", Some(b"two")), (Some(b"two".to_vec()), true));
}

#[test]
fn a_song_whose_details_changed_is_read_again() {
    // Players often send the new title first and the new cover a moment later.
    let mut cache = CoverCache::new();
    read(&mut cache, "spotify", "song", Some(b"old cover"));
    cache.forget("spotify");
    assert_eq!(
        read(&mut cache, "spotify", "song", Some(b"new cover")),
        (Some(b"new cover".to_vec()), true)
    );
}

#[test]
fn forgetting_one_source_leaves_the_others() {
    let mut cache = CoverCache::new();
    read(&mut cache, "spotify", "song", Some(b"one"));
    read(&mut cache, "chrome", "video", Some(b"two"));
    cache.forget("spotify");
    assert_eq!(read(&mut cache, "chrome", "video", Some(b"other")), (Some(b"two".to_vec()), false));
}

#[test]
fn a_cover_that_could_not_be_read_is_tried_again() {
    let mut cache = CoverCache::new();
    assert_eq!(read(&mut cache, "spotify", "song", None), (None, true));
    assert_eq!(read(&mut cache, "spotify", "song", Some(b"one")), (Some(b"one".to_vec()), true));
}

#[test]
fn a_cover_that_went_away_is_not_kept() {
    let mut cache = CoverCache::new();
    read(&mut cache, "spotify", "song", Some(b"one"));
    cache.forget("spotify");
    assert_eq!(read(&mut cache, "spotify", "song", None), (None, true));
}

#[test]
fn sources_that_are_gone_are_dropped() {
    let mut cache = CoverCache::new();
    read(&mut cache, "spotify", "song", Some(b"one"));
    read(&mut cache, "chrome", "video", Some(b"two"));
    cache.keep_only(&["chrome".to_string()]);
    assert_eq!(read(&mut cache, "spotify", "song", Some(b"again")), (Some(b"again".to_vec()), true));
    assert_eq!(read(&mut cache, "chrome", "video", Some(b"other")), (Some(b"two".to_vec()), false));
}
