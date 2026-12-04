//! The app's cache on disk (`app_core::disk_cache`), shared by everything that
//! fetches: lyrics, music videos found, an artist's albums and their covers. A
//! song heard before shows at once, without asking the internet again.

use std::path::PathBuf;
use std::sync::OnceLock;
use std::time::Duration;

use app_core::disk_cache::DiskCache;
use serde::{de::DeserializeOwned, Serialize};

static CACHE: OnceLock<DiskCache> = OnceLock::new();
/// The most the cache takes on disk; past it, what was used least recently goes.
const MOST_BYTES: u64 = 2 * 1024 * 1024 * 1024;
pub const DAY: Duration = Duration::from_secs(24 * 60 * 60);

/// Called once as the app starts, with the folder to keep the cache in.
pub fn start(dir: PathBuf) {
    let _ = CACHE.set(DiskCache::new(dir, MOST_BYTES));
}

pub fn get_bytes(kind: &str, key: &str, max_age: Duration) -> Option<Vec<u8>> {
    let kept = CACHE.get()?.get(kind, key, max_age);
    #[cfg(debug_assertions)]
    if kept.is_some() {
        eprintln!("cache: {kind} kept");
    }
    kept
}

pub fn put_bytes(kind: &str, key: &str, bytes: &[u8]) {
    if let Some(cache) = CACHE.get() {
        cache.put(kind, key, bytes);
    }
}

/// A kept answer read back; `None` when there is none, it is too old, or it
/// no longer reads as one (written by another version).
pub fn get<T: DeserializeOwned>(kind: &str, key: &str, max_age: Duration) -> Option<T> {
    serde_json::from_slice(&get_bytes(kind, key, max_age)?).ok()
}

pub fn put<T: Serialize>(kind: &str, key: &str, value: &T) {
    if let Ok(bytes) = serde_json::to_vec(value) {
        put_bytes(kind, key, &bytes);
    }
}

/// Forgets everything kept (the tray's "Clear saved lyrics and covers").
pub fn clear() {
    if let Some(cache) = CACHE.get() {
        cache.clear();
    }
}
