//! The program a browser starts for the extension. It carries messages
//! between the browser and the running app, and does nothing else: no
//! internet, no files. With no app running it waits, asleep, and it ends
//! when the browser closes its end.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::io;
use std::sync::{Arc, Mutex};

use app_core::companion::{read_frame, write_frame, Door, Pipe, ASK, MAIN};

type Link = Arc<Mutex<Option<Arc<Pipe>>>>;

fn main() {
    let link = Link::default();
    let theirs = Arc::clone(&link);
    std::thread::spawn(move || to_browser(theirs));

    // From the browser to the app. What arrives while the app is away is
    // dropped: the tabs are asked afresh when it comes back.
    let mut from_browser = io::stdin().lock();
    while let Ok(Some(frame)) = read_frame(&mut from_browser) {
        if frame.is_empty() {
            continue;
        }
        let pipe = link.lock().ok().and_then(|link| link.clone());
        if let Some(pipe) = pipe {
            if write_frame(&mut &*pipe, &frame).is_err() {
                pipe.close();
            }
        }
    }
    std::process::exit(0);
}

/// From the app to the browser, for as long as the app is there; then asleep
/// until it says it is back.
fn to_browser(link: Link) {
    // The app sits beside this program; nothing else is talked to.
    let app = std::env::current_exe()
        .ok()
        .and_then(|me| Some(me.parent()?.join(format!("app-name{}", std::env::consts::EXE_SUFFIX))));
    let Some(Ok(door)) = app.map(|app| Door::new(MAIN, &app)) else {
        return;
    };
    let mut to_browser = io::stdout().lock();
    loop {
        door.wait();
        let pipe = match door.connect() {
            Ok(pipe) => pipe,
            Err(_) => {
                // The app said it was listening and is not (it crashed).
                door.forget();
                match door.connect() {
                    Ok(pipe) => pipe,
                    Err(_) => continue,
                }
            }
        };
        let pipe = Arc::new(pipe);
        if let Ok(mut link) = link.lock() {
            *link = Some(Arc::clone(&pipe));
        }
        // The app knows nothing yet: every music tab says where it is.
        let mut alive = write_frame(&mut to_browser, ASK.as_bytes()).is_ok();
        while alive {
            match read_frame(&mut &*pipe) {
                Ok(Some(frame)) if frame.is_empty() => {}
                Ok(Some(frame)) => alive = write_frame(&mut to_browser, &frame).is_ok(),
                _ => break,
            }
        }
        if let Ok(mut link) = link.lock() {
            *link = None;
        }
        if !alive {
            // The browser is gone.
            std::process::exit(0);
        }
    }
}
