//! Updating itself from a folder on this computer: each new build's installer
//! is put in the app's own `updates` folder, and the app, while nothing plays,
//! installs the newest one above its own version, quietly, and starts again
//! as the new version. Nothing is fetched from anywhere.

use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use app_core::update::{newest, stale, Version};
use tauri::{AppHandle, Manager};

use crate::{now_ms, MediaState};

/// The first look comes a little after starting, then one every so often.
const FIRST_LOOK: Duration = Duration::from_secs(30);
const LOOK_EVERY: Duration = Duration::from_secs(60);
/// A file changed more recently than this may still be being copied in.
const SETTLED: Duration = Duration::from_secs(15);
/// What was last tried, so an installer that fails is not run again and again.
const LAST_TRY: &str = "last-try.txt";
/// What the last look found, to see why an update has or has not happened.
const LOG: &str = "update-log.txt";

/// The folder new builds are put in: `updates` in the app's local data folder.
pub fn folder(app: &AppHandle) -> Option<PathBuf> {
    app.path().app_local_data_dir().ok().map(|dir| dir.join("updates"))
}

/// Starts looking for updates in the background.
pub fn start(app: &AppHandle) {
    // The new builds are Windows installers.
    if cfg!(target_os = "macos") {
        return;
    }
    let app = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(FIRST_LOOK);
        loop {
            look(&app);
            std::thread::sleep(LOOK_EVERY);
        }
    });
}

fn look(app: &AppHandle) {
    let Some(dir) = folder(app) else { return };
    if std::fs::create_dir_all(&dir).is_err() {
        return;
    }
    let Some(current) = Version::parse(&app.package_info().version.to_string()) else { return };
    let Some(product) = app.config().product_name.clone() else { return };
    let files: Vec<String> = std::fs::read_dir(&dir)
        .map(|entries| entries.flatten().filter_map(|entry| entry.file_name().into_string().ok()).collect())
        .unwrap_or_default();

    // Installers of this version or older are done with.
    for file in stale(files.iter().map(String::as_str), &product, &current) {
        let _ = std::fs::remove_file(dir.join(file));
    }

    let log = |text: String| {
        let _ = std::fs::write(dir.join(LOG), format!("{}s after starting: {text}\n", now_ms(app) / 1000));
    };
    let Some((version, file)) = newest(files.iter().map(String::as_str), &product, &current) else {
        return log(format!("on {current}, nothing newer"));
    };
    let installer = dir.join(&file);
    if !settled(&installer) {
        return log(format!("on {current}, {version} is still being copied in"));
    }
    if playing(app) {
        return log(format!("on {current}, {version} waits until nothing plays"));
    }
    // Tried once already and still not on it: that installer does not work.
    let tried = dir.join(LAST_TRY);
    if std::fs::read_to_string(&tried).is_ok_and(|text| text.trim() == version.to_string()) {
        return log(format!("on {current}, {version} was tried and did not take"));
    }
    let _ = std::fs::write(&tried, version.to_string());

    // Silent, keeping the shortcuts and the start-up entry as they are, and
    // starting the new version when done. The installer ends this copy first.
    match std::process::Command::new(&installer).args(["/S", "/NS", "/UPDATE", "/R"]).spawn() {
        Ok(_) => {
            log(format!("on {current}, installing {version}"));
            app.exit(0);
        }
        Err(error) => log(format!("on {current}, could not start {version}: {error}")),
    }
}

/// Whether the file has stopped changing, so it is whole.
fn settled(file: &Path) -> bool {
    std::fs::metadata(file)
        .and_then(|meta| meta.modified())
        .ok()
        .and_then(|modified| SystemTime::now().duration_since(modified).ok())
        .is_some_and(|age| age >= SETTLED)
}

/// Whether music is playing (or stopped only just now): no update then.
fn playing(app: &AppHandle) -> bool {
    app.state::<MediaState>().0.lock().map(|state| state.is_active(now_ms(app))).unwrap_or(true)
}
