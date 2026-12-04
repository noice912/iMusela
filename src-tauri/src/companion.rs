//! What the browser extension says, folded into what Windows says is playing.
//!
//! Only while "Music sites in the browser" is on does the app listen at all:
//! then one thread sleeps until a browser's host connects, and one per browser
//! sleeps until that browser says something. Off, there is no pipe and no thread.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use app_core::companion::{self, register, unregister, Listener, Message, Pipe, Report, Site, MAIN};
use app_core::media::Session;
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
                companion::merge(sessions, Some(report))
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
            .join("companion.exe"),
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

/// Sleeps until this browser says something; ends when it goes away.
fn listen(app: AppHandle, id: u64, pipe: Arc<Pipe>) {
    let mut from = &*pipe;
    while let Ok(Some(bytes)) = companion::read_frame(&mut from) {
        let report = match companion::parse(&bytes, wall_ms()) {
            Some(Message::Now(report)) => Some(report),
            Some(Message::Gone) => None,
            None => continue,
        };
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
