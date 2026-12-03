//! What was fetched once, kept on disk so it is not fetched again: lyrics,
//! music videos found, an artist's albums, covers. Each answer is one file,
//! named for what kind it is and what it answers. Past its size the files used
//! least recently go first. Everything here fails quietly: a cache that cannot
//! be read or written only means asking the internet again.

use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

pub struct DiskCache {
    dir: PathBuf,
    most_bytes: u64,
}

impl DiskCache {
    pub fn new(dir: PathBuf, most_bytes: u64) -> DiskCache {
        DiskCache { dir, most_bytes }
    }

    /// What was kept for `key`, if it was kept no longer than `max_age` ago.
    pub fn get(&self, kind: &str, key: &str, max_age: Duration) -> Option<Vec<u8>> {
        let path = self.path(kind, key);
        let kept = fs::read(&path).ok()?;
        let (stamp, bytes) = kept.split_first_chunk::<8>()?;
        let written = UNIX_EPOCH + Duration::from_millis(u64::from_le_bytes(*stamp));
        let age = SystemTime::now().duration_since(written).unwrap_or_default();
        if age > max_age {
            return None;
        }
        // Used now: the last to go when room is needed.
        if let Ok(file) = fs::File::options().write(true).open(&path) {
            let _ = file.set_modified(SystemTime::now());
        }
        Some(bytes.to_vec())
    }

    /// Keeps `bytes` for `key`, in place of anything kept for it before.
    pub fn put(&self, kind: &str, key: &str, bytes: &[u8]) {
        if fs::create_dir_all(&self.dir).is_err() {
            return;
        }
        let now = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |since| since.as_millis() as u64);
        let path = self.path(kind, key);
        // Written beside it, then put in its place, so a reader never sees half.
        let fresh = path.with_extension("new");
        let written = fs::File::create(&fresh).and_then(|mut file| {
            file.write_all(&now.to_le_bytes())?;
            file.write_all(bytes)
        });
        if written.is_err() || fs::rename(&fresh, &path).is_err() {
            let _ = fs::remove_file(&fresh);
            return;
        }
        self.trim();
    }

    /// Forgets everything kept.
    pub fn clear(&self) {
        let _ = fs::remove_dir_all(&self.dir);
    }

    /// Removes the files used least recently until the rest fit.
    fn trim(&self) {
        let Ok(entries) = fs::read_dir(&self.dir) else { return };
        let mut files: Vec<(SystemTime, u64, PathBuf)> = entries
            .filter_map(Result::ok)
            .filter_map(|entry| {
                let meta = entry.metadata().ok()?;
                meta.is_file().then(|| (meta.modified().unwrap_or(UNIX_EPOCH), meta.len(), entry.path()))
            })
            .collect();
        let mut total: u64 = files.iter().map(|(_, size, _)| size).sum();
        if total <= self.most_bytes {
            return;
        }
        files.sort_by_key(|(used, _, _)| *used);
        for (_, size, path) in files {
            if total <= self.most_bytes {
                break;
            }
            if fs::remove_file(&path).is_ok() {
                total = total.saturating_sub(size);
            }
        }
    }

    fn path(&self, kind: &str, key: &str) -> PathBuf {
        let safe: String = kind.chars().filter(char::is_ascii_alphanumeric).collect();
        self.dir.join(format!("{safe}-{:016x}.bin", fnv1a(key)))
    }
}

/// A short, stable name for any key (the same in every run and version).
fn fnv1a(text: &str) -> u64 {
    text.bytes().fold(0xcbf2_9ce4_8422_2325, |hash, byte| (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3))
}
