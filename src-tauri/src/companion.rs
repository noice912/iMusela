//! What the browser extension says, folded into what Windows says is playing.
//!
//! Only while "Music sites in the browser" is on does the app listen at all:
//! then one thread sleeps until a browser's host connects, and one per browser
//! sleeps until that browser says something. Off, there is no pipe and no thread.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use app_core::companion::{self, register, unregister, Listener, Message, Pipe, Report, Site, MAIN};
use app_core::media::{Command, MediaControl, Session, SystemMediaControl};
use tauri::{AppHandle, Manager};

use crate::{lyrics::wall_ms, SettingsState, Wake, Waker};

#[derive(Default)]
pub struct Companion {
    inner: Mutex<Inner>,
}

#[derive(Default)]
struct Inner {
    listener: Option<Arc<Listener>>,
    /// Listening could not be started; not tried again until switched off and on.
    failed: bool,
    browsers: HashMap<u64, Browser>,
    next_id: u64,
    /// The covers of songs that browsers play, which a Mac does not hand over:
    /// by title and artist, `None` while looking and when there is none.
    #[cfg(target_os = "macos")]
    covers: HashMap<(String, String), Option<Vec<u8>>>,
    /// What Windows last said, before any report was folded in.
    heard: Vec<Session>,
}

struct Browser {
    pipe: Arc<Pipe>,
    report: Option<Report>,
}

impl Inner {
    fn merged(&self) -> Vec<Session> {
        self.browsers
            .values()
            .filter_map(|browser| browser.report.as_ref())
            .fold(self.heard.clone(), |sessions, report| {
                #[allow(unused_mut)]
                let mut sessions = companion::merge(sessions, Some(report));
                // A Mac does not list what browsers play: the report is the song.
                #[cfg(target_os = "macos")]
                {
                    let mut session = companion::standing(report);
                    let cover = self.covers.get(&(report.title.clone(), report.artist.clone()));
                    if let (Some(track), Some(cover)) = (session.track.as_mut(), cover) {
                        track.artwork = cover.clone();
                    }
                    sessions.push(session);
                }
                sessions
            })
    }
}

/// Where the browsers are told the host program is.
fn manifest_path(app: &AppHandle) -> Option<PathBuf> {
    app.path()
        .app_config_dir()
        .ok()
        .map(|dir| dir.join("companion-host.json"))
}

/// The host program sits beside the app.
fn host_path() -> Option<PathBuf> {
    Some(
        std::env::current_exe()
            .ok()?
            .parent()?
            .join(format!("companion{}", std::env::consts::EXE_SUFFIX)),
    )
}

/// Starts or stops listening as the setting says. True when that changed
/// what the sessions should look like.
pub fn sync(app: &AppHandle) -> bool {
    let on = app
        .state::<SettingsState>()
        .0
        .lock()
        .map(|settings| settings.companion_on)
        .unwrap_or(false);
    let state = app.state::<Companion>();
    let Ok(mut inner) = state.inner.lock() else {
        return false;
    };
    if !on {
        inner.failed = false;
        let Some(listener) = inner.listener.take() else {
            return false;
        };
        listener.close();
        for browser in inner.browsers.values() {
            browser.pipe.close();
        }
        inner.browsers.clear();
        if let Some(manifest) = manifest_path(app) {
            unregister(&manifest);
        }
        return true;
    }
    if inner.listener.is_some() || inner.failed {
        return false;
    }
    let started = (|| {
        let (host, manifest) = host_path()
            .zip(manifest_path(app))
            .ok_or(std::io::ErrorKind::NotFound)?;
        register(&host, &manifest)?;
        Listener::serve(MAIN)
    })();
    match started {
        Ok(listener) => {
            let listener = Arc::new(listener);
            inner.listener = Some(Arc::clone(&listener));
            let app = app.clone();
            std::thread::spawn(move || accept(app, listener));
        }
        Err(error) => {
            eprintln!("could not listen for the browser: {error}");
            inner.failed = true;
        }
    }
    false
}

/// Windows said what is playing: remember it, and give it back with the
/// browsers' reports folded in.
pub fn hear(app: &AppHandle, sessions: Vec<Session>) -> Vec<Session> {
    match app.state::<Companion>().inner.lock() {
        Ok(mut inner) => {
            inner.heard = sessions;
            inner.merged()
        }
        Err(_) => sessions,
    }
}

/// What Windows last said, with the reports as they are now.
pub fn again(app: &AppHandle) -> Vec<Session> {
    app.state::<Companion>()
        .inner
        .lock()
        .map(|inner| inner.merged())
        .unwrap_or_default()
}

/// Asks the browser to open `site`'s own search for `words`. False when no
/// browser with the extension is connected.
pub fn search_on(app: &AppHandle, site: Site, words: &str) -> bool {
    tell_browser(app, site, &companion::search_message(site, words))
}

/// Sends `message` to the browser playing `site` (or any browser with the
/// extension). False when none is connected.
pub fn tell_browser(app: &AppHandle, site: Site, message: &str) -> bool {
    let pipe = app
        .state::<Companion>()
        .inner
        .lock()
        .ok()
        .and_then(|inner| {
            let on_site = |browser: &&Browser| {
                browser
                    .report
                    .as_ref()
                    .is_some_and(|report| report.site == site)
            };
            inner
                .browsers
                .values()
                .find(on_site)
                .or_else(|| inner.browsers.values().next())
                .map(|browser| Arc::clone(&browser.pipe))
        });
    let Some(pipe) = pipe else {
        return false;
    };
    companion::write_frame(&mut &*pipe, message.as_bytes()).is_ok()
}

/// Presses a player's button: through the browser's extension for a song that
/// only the extension told of (on a Mac), else through the system. Waits for
/// the answer, so not for the main thread.
pub fn press(app: &AppHandle, session_id: &str, command: Command) -> Result<(), String> {
    if let Some(site) = companion::standing_site(session_id) {
        return tell_browser(app, site, &companion::press_message(command))
            .then_some(())
            .ok_or_else(|| "the browser is not connected".into());
    }
    SystemMediaControl.send(session_id, command)
}

fn wake(app: &AppHandle) {
    if let Ok(waker) = app.state::<Waker>().0.lock() {
        let _ = waker.send(Wake::Companion);
    }
}

/// Sleeps until a browser's host connects; ends when listening is switched off.
fn accept(app: AppHandle, listener: Arc<Listener>) {
    while let Ok(pipe) = listener.accept() {
        let pipe = Arc::new(pipe);
        let id = {
            let state = app.state::<Companion>();
            let Ok(mut inner) = state.inner.lock() else {
                return;
            };
            let still_on = inner
                .listener
                .as_ref()
                .is_some_and(|current| Arc::ptr_eq(current, &listener));
            if !still_on {
                return;
            }
            inner.next_id += 1;
            let id = inner.next_id;
            inner.browsers.insert(
                id,
                Browser {
                    pipe: Arc::clone(&pipe),
                    report: None,
                },
            );
            id
        };
        let app = app.clone();
        std::thread::spawn(move || listen(app, id, pipe));
    }
}

/// How many covers are held at once, and how wide they are asked for.
#[cfg(target_os = "macos")]
const MOST_COVERS: usize = 20;
#[cfg(target_os = "macos")]
const COVER_PIXELS: u32 = 600;

/// Looks the song's cover up in Apple's catalogue, as the search does, once
/// per song and on a thread of its own.
#[cfg(target_os = "macos")]
fn look_for_cover(app: &AppHandle, report: &Report) {
    use app_core::catalog::{bigger_cover, itunes::Itunes, lead_artist, Catalog};
    let (title, artist) = (report.title.clone(), report.artist.clone());
    if let Ok(mut inner) = app.state::<Companion>().inner.lock() {
        if inner.covers.contains_key(&(title.clone(), artist.clone())) {
            return;
        }
        if inner.covers.len() >= MOST_COVERS {
            inner.covers.clear();
        }
        inner.covers.insert((title.clone(), artist.clone()), None);
    }
    let app = app.clone();
    std::thread::spawn(move || {
        let itunes = Itunes::new();
        let lead = lead_artist(&artist).to_lowercase();
        let found = itunes.songs(&format!("{artist} {title}")).unwrap_or_else(|error| {
            eprintln!("could not look for the song's cover: {error}");
            Vec::new()
        });
        let url = found
            .into_iter()
            .filter(|song| app_core::open::is_the_song(&title, &song.title) && song.artist.to_lowercase().contains(&lead))
            .map(|song| song.cover_url)
            .find(|url| !url.is_empty());
        let Some(address) = url.map(|url| bigger_cover(&url, COVER_PIXELS)) else { return };
        let kept = crate::cache::get_bytes("cover", &address, 180 * crate::cache::DAY);
        let cover = kept.or_else(|| {
            let bytes = itunes.cover(&address).ok()?;
            crate::cache::put_bytes("cover", &address, &bytes);
            Some(bytes)
        });
        if let Some(cover) = cover {
            if let Ok(mut inner) = app.state::<Companion>().inner.lock() {
                inner.covers.insert((title, artist), Some(cover));
            }
            wake(&app);
        }
    });
}

/// Sleeps until this browser says something; ends when it goes away.
fn listen(app: AppHandle, id: u64, pipe: Arc<Pipe>) {
    let mut from = &*pipe;
    while let Ok(Some(bytes)) = companion::read_frame(&mut from) {
        let report = match companion::parse(&bytes, wall_ms()) {
            Some(Message::Now(report)) => Some(report),
            Some(Message::Gone) => None,
            None => continue,
        };
        #[cfg(target_os = "macos")]
        if let Some(report) = &report {
            look_for_cover(&app, report);
        }
        let known = app
            .state::<Companion>()
            .inner
            .lock()
            .ok()
            .and_then(|mut inner| {
                inner
                    .browsers
                    .get_mut(&id)
                    .map(|browser| browser.report = report)
            })
            .is_some();
        if !known {
            return;
        }
        wake(&app);
    }
    let gone = app
        .state::<Companion>()
        .inner
        .lock()
        .map(|mut inner| inner.browsers.remove(&id).is_some())
        .unwrap_or(false);
    if gone {
        wake(&app);
    }
}
