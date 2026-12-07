//! Writing iMusela's files into Equalizer APO's config folder. Only its own
//! two files are written, and one line of `config.txt`; Equalizer APO sees
//! the change and loads it by itself.

use std::fs;
use std::io;
use std::path::Path;
use std::thread::sleep;
use std::time::Duration;

use super::apo::{self, AMBIENCE_FILE, CONFIG_FILE, FILE_NAME};
use super::{Fx, Output, Sound};

/// What `apply` left in place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Applied {
    /// The equaliser and effects, on the chosen device.
    Equalised,
    /// iMusela's file, with nothing in it.
    Neutral,
    /// Nothing: iMusela has never written there and has nothing to say.
    Nothing,
}

/// How often, and how far apart, a replace is tried while Equalizer APO is
/// still reading the file.
const TRIES: u32 = 10;
const BETWEEN_TRIES: Duration = Duration::from_millis(100);

/// Writes `bytes` to `path` unless it holds them already, all at once: a
/// `.tmp` file beside it, then a replace. True when the file changed.
pub fn write_if_changed(path: &Path, bytes: &[u8]) -> io::Result<bool> {
    if fs::read(path).is_ok_and(|old| old == bytes) {
        return Ok(false);
    }
    let mut temporary = path.as_os_str().to_owned();
    temporary.push(".tmp");
    let temporary = Path::new(&temporary);
    fs::write(temporary, bytes)?;
    let mut tried = 0;
    loop {
        match fs::rename(temporary, path) {
            Ok(()) => return Ok(true),
            Err(_) if tried + 1 < TRIES => {
                tried += 1;
                sleep(BETWEEN_TRIES);
            }
            Err(error) => {
                let _ = fs::remove_file(temporary);
                return Err(error);
            }
        }
    }
}

/// Brings iMusela's files in `dir` in line with `sound`, for `output` (the
/// chosen device, None when it is not connected), `attached` saying whether
/// Equalizer APO works on it. Then makes sure `config.txt` loads the file.
pub fn apply(dir: &Path, sound: &Sound, output: Option<&Output>, attached: bool) -> io::Result<Applied> {
    let ours = dir.join(FILE_NAME);
    let selector = output.filter(|_| attached).and_then(|output| apo::device_selector(&output.id).map(|s| (output, s)));
    let (applied, text) = match selector {
        Some((output, selector)) if sound.eq_on => {
            let fx = Fx::from(sound);
            if fx.ambience_wet > 0.0 {
                // Before the text that names it.
                write_if_changed(&dir.join(AMBIENCE_FILE), &super::ambience::wav(fx.ambience_level, output.rate))?;
            }
            (Applied::Equalised, apo::generate(&fx, &selector, output.channels))
        }
        _ if ours.exists() => (Applied::Neutral, apo::neutral_text()),
        _ => return Ok(Applied::Nothing),
    };
    write_if_changed(&ours, text.as_bytes())?;
    let config_path = dir.join(CONFIG_FILE);
    let config = match fs::read(&config_path) {
        Ok(bytes) => String::from_utf8(bytes)
            .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "config.txt is not text iMusela can change"))?,
        Err(error) if error.kind() == io::ErrorKind::NotFound => String::new(),
        Err(error) => return Err(error),
    };
    if let Some(changed) = apo::ensure_include(&config) {
        write_if_changed(&config_path, changed.as_bytes())?;
    }
    Ok(applied)
}
