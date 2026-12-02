//! Prints each media-session snapshot as it arrives. Runs until Ctrl+C.
//! Usage: cargo run -p app-core --example sessions

#[cfg(windows)]
fn main() {
    use app_core::media::{windows::WindowsMediaSource, MediaEvent, MediaSource};

    let (tx, rx) = std::sync::mpsc::channel();
    WindowsMediaSource::new().subscribe(tx);
    let mut n = 0;
    for MediaEvent::Changed(sessions) in rx {
        n += 1;
        println!("--- snapshot {n}: {} session(s)", sessions.len());
        for s in sessions {
            println!("  app: {:?}  id: {}  playing: {}", s.app, s.id, s.playing);
            match s.track {
                Some(t) => println!(
                    "    title: {:?}  artist: {:?}  album: {:?}  duration_ms: {:?}  position_ms: {}  artwork bytes: {}",
                    t.title,
                    t.artist,
                    t.album,
                    t.duration_ms,
                    s.position_ms,
                    t.artwork.map_or(0, |a| a.len())
                ),
                None => println!("    no track info  position_ms: {}", s.position_ms),
            }
        }
    }
}

#[cfg(not(windows))]
fn main() {
    eprintln!("This example needs Windows.");
}
