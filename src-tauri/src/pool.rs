//! Signing in to the owner's pool site (see `app_core::pool`), and asking it
//! as the one signed in. The site opens in a window of the app's own, where
//! the friend signs in with their invite code and Spotify account as on the
//! site itself; the app only reads the site's sign-in cookie, which stays in
//! the app's web view, where the site keeps it. Built without the site's
//! address (`APP_POOL_SITE`), the app shows none of this.

use std::sync::Mutex;
use std::time::{Duration, Instant};

use app_core::pool::{session_cookie, Pool, PoolError};
use crate::ForThisSystem as _;
use tauri::{AppHandle, Manager, Url, WebviewUrl, WebviewWindowBuilder};

const LABEL: &str = "pool";
/// How often the sign-in window is looked at for the sign-in, and for how long.
const LOOK_EVERY: Duration = Duration::from_millis(1500);
const LOOK_FOR: Duration = Duration::from_secs(20 * 60);

/// The site's address, built into the app. A debug build may take it from its
/// surroundings instead, for tests. Only a secure address is used, or this
/// computer's own in a debug build.
pub fn site() -> Option<String> {
    #[cfg(debug_assertions)]
    if let Ok(site) = std::env::var("APP_POOL_SITE") {
        return (site.starts_with("https://") || site.starts_with("http://127.0.0.1:")).then_some(site);
    }
    option_env!("APP_POOL_SITE").filter(|site| site.starts_with("https://")).map(str::to_string)
}

/// Whether the friend is signed in, as last found out.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Status {
    #[default]
    Unknown,
    SignedOut,
    /// Signed in, with the name the site gives them, if any.
    SignedIn(Option<String>),
}

#[derive(Default)]
pub struct PoolState(Mutex<Status>);

pub fn status(app: &AppHandle) -> Status {
    app.state::<PoolState>().0.lock().map(|status| status.clone()).unwrap_or_default()
}

fn set_status(app: &AppHandle, status: Status) {
    let changed = app
        .state::<PoolState>()
        .0
        .lock()
        .map(|mut now| std::mem::replace(&mut *now, status.clone()) != status)
        .unwrap_or(false);
    if changed {
        crate::tray::refresh(app);
    }
}

/// The site's sign-in, read from the app's web view. Never on the main thread
/// (reading the cookies waits on it).
fn session(app: &AppHandle) -> Option<String> {
    let url = Url::parse(&site()?).ok()?;
    let window = app.get_webview_window(LABEL).or_else(|| app.webview_windows().into_values().next())?;
    let cookies = window.cookies_for_url(url).ok()?;
    session_cookie(cookies.into_iter().map(|cookie| (cookie.name().to_string(), cookie.value().to_string())))
}

/// The pool, asked as the one signed in; `None` when not signed in.
pub fn client(app: &AppHandle) -> Option<Pool> {
    if matches!(status(app), Status::SignedOut) {
        return None;
    }
    Some(Pool::new(&site()?, &session(app)?))
}

/// The pool no longer knows the sign-in.
pub fn signed_out(app: &AppHandle) {
    set_status(app, Status::SignedOut);
}

/// Finds out whether the friend is signed in. Not for the main thread.
pub fn check(app: &AppHandle) {
    if site().is_none() {
        return;
    }
    let Some(session) = session(app) else {
        set_status(app, Status::SignedOut);
        return;
    };
    match Pool::new(&site().unwrap_or_default(), &session).me() {
        Ok(me) if me.logged_in => set_status(app, Status::SignedIn(me.display_name)),
        Ok(_) | Err(PoolError::SignedOut) => set_status(app, Status::SignedOut),
        Err(error) => eprintln!("could not ask the pool who is signed in: {error:?}"),
    }
}

/// Opens the site to sign in, then watches for the sign-in and closes it once there.
pub fn sign_in(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(LABEL) {
        let _ = window.set_focus();
        return;
    }
    let Some(url) = site().and_then(|site| Url::parse(&site).ok()) else {
        return;
    };
    let built = WebviewWindowBuilder::new(app, LABEL, WebviewUrl::External(url))
        .title("Sign in to the pool")
        .inner_size(460.0, 760.0)
        .center()
        // A test build that must leave the keyboard alone shows it without taking focus.
        .focused(!(cfg!(debug_assertions) && std::env::var_os("APP_NO_KEYBOARD").is_some()))
        .additional_browser_args(crate::BROWSER_ARGS)
        .for_this_system()
        .build();
    if let Err(error) = built {
        eprintln!("could not open the pool: {error}");
        return;
    }
    let app = app.clone();
    std::thread::spawn(move || {
        let started = Instant::now();
        while started.elapsed() < LOOK_FOR {
            std::thread::sleep(LOOK_EVERY);
            let Some(window) = app.get_webview_window(LABEL) else {
                // Closed by hand: whatever it got to.
                check(&app);
                return;
            };
            let Some(session) = session(&app) else { continue };
            let Some(site) = site() else { return };
            if let Ok(me) = Pool::new(&site, &session).me() {
                if me.logged_in {
                    set_status(&app, Status::SignedIn(me.display_name));
                    let _ = window.close();
                    return;
                }
            }
        }
    });
}

/// Signs out at the pool and forgets the sign-in. Not for the main thread.
pub fn sign_out(app: &AppHandle) {
    if let Some(pool) = site().zip(session(app)).map(|(site, session)| Pool::new(&site, &session)) {
        if let Err(error) = pool.sign_out() {
            eprintln!("could not sign out at the pool: {error:?}");
        }
    }
    let cookies = site().and_then(|site| Url::parse(&site).ok()).and_then(|url| {
        let window = app.webview_windows().into_values().next()?;
        Some((window.cookies_for_url(url).ok()?, window))
    });
    if let Some((cookies, window)) = cookies {
        for cookie in cookies.into_iter().filter(|cookie| cookie.name() == app_core::pool::SESSION_COOKIE) {
            let _ = window.delete_cookie(cookie);
        }
    }
    set_status(app, Status::SignedOut);
}
