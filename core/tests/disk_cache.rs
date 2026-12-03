//! The cache on disk: what was fetched once is not fetched again.

use std::thread::sleep;
use std::time::Duration;

use app_core::disk_cache::DiskCache;

const LONG: Duration = Duration::from_secs(3600);

#[test]
fn what_is_kept_comes_back() {
    let dir = tempfile::tempdir().unwrap();
    let cache = DiskCache::new(dir.path().join("cache"), 1 << 20);
    cache.put("lyrics", "Blue Sky|The Band", b"words");
    assert_eq!(cache.get("lyrics", "Blue Sky|The Band", LONG), Some(b"words".to_vec()));
}

#[test]
fn what_was_never_kept_is_not_there() {
    let dir = tempfile::tempdir().unwrap();
    let cache = DiskCache::new(dir.path().to_path_buf(), 1 << 20);
    assert_eq!(cache.get("lyrics", "nothing", LONG), None);
}

#[test]
fn kinds_do_not_mix() {
    let dir = tempfile::tempdir().unwrap();
    let cache = DiskCache::new(dir.path().to_path_buf(), 1 << 20);
    cache.put("lyrics", "same", b"a");
    cache.put("video", "same", b"b");
    assert_eq!(cache.get("lyrics", "same", LONG), Some(b"a".to_vec()));
    assert_eq!(cache.get("video", "same", LONG), Some(b"b".to_vec()));
}

#[test]
fn a_newer_answer_replaces_the_old_one() {
    let dir = tempfile::tempdir().unwrap();
    let cache = DiskCache::new(dir.path().to_path_buf(), 1 << 20);
    cache.put("albums", "The Band", b"old");
    cache.put("albums", "The Band", b"new");
    assert_eq!(cache.get("albums", "The Band", LONG), Some(b"new".to_vec()));
}

#[test]
fn an_answer_older_than_asked_for_is_not_used() {
    let dir = tempfile::tempdir().unwrap();
    let cache = DiskCache::new(dir.path().to_path_buf(), 1 << 20);
    cache.put("lyrics", "song", b"");
    sleep(Duration::from_millis(30));
    assert_eq!(cache.get("lyrics", "song", Duration::from_millis(10)), None);
    assert_eq!(cache.get("lyrics", "song", LONG), Some(Vec::new()));
}

#[test]
fn over_its_size_the_least_recently_used_go_first() {
    let dir = tempfile::tempdir().unwrap();
    let cache = DiskCache::new(dir.path().to_path_buf(), 1000);
    cache.put("cover", "one", &[1; 400]);
    sleep(Duration::from_millis(30));
    cache.put("cover", "two", &[2; 400]);
    sleep(Duration::from_millis(30));
    // Reading "one" makes it recent again, so "two" is the oldest now.
    assert!(cache.get("cover", "one", LONG).is_some());
    sleep(Duration::from_millis(30));
    cache.put("cover", "three", &[3; 400]);
    assert!(cache.get("cover", "one", LONG).is_some());
    assert_eq!(cache.get("cover", "two", LONG), None);
    assert!(cache.get("cover", "three", LONG).is_some());
}

#[test]
fn clearing_empties_it() {
    let dir = tempfile::tempdir().unwrap();
    let cache = DiskCache::new(dir.path().join("cache"), 1 << 20);
    cache.put("lyrics", "song", b"words");
    cache.clear();
    assert_eq!(cache.get("lyrics", "song", LONG), None);
    cache.put("lyrics", "song", b"again");
    assert_eq!(cache.get("lyrics", "song", LONG), Some(b"again".to_vec()));
}
