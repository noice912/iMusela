//! Prints each media-session snapshot as it arrives, for a number of seconds
//! (default 5). Pass `quiet` to leave out titles, artists and albums.
//! Usage: cargo run -p app-core --example sessions -- [seconds] [quiet]

#[cfg(windows)]
fn main() {
    use app_core::media::{windows::WindowsMediaSource, MediaEvent, MediaSource};

    use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

    let args: Vec<String> = std::env::args().skip(1).collect();
    let seconds: u64 = args.iter().find_map(|arg| arg.parse().ok()).unwrap_or(5);
    let quiet = args.iter().any(|arg| arg == "quiet");
    let (tx, rx) = std::sync::mpsc::channel();
    WindowsMediaSource::new().subscribe(tx);
    let start = Instant::now();
    let mut n = 0;
    while let Some(left) = Duration::from_secs(seconds).checked_sub(start.elapsed()) {
        let Ok(MediaEvent::Changed(sessions)) = rx.recv_timeout(left) else {
            break;
        };
        n += 1;
        let wall = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64);
        println!("--- {} ms, snapshot {n}: {} session(s)", start.elapsed().as_millis(), sessions.len());
        for s in sessions {
            println!("  app: {:?}  id: {}  playing: {}", s.app, s.id, s.playing);
            match s.position_stamp_ms {
                Some(stamp) => println!(
                    "    position_ms: {}  reported {} ms ago",
                    s.position_ms,
                    wall as i64 - stamp as i64
                ),
                None => println!("    position_ms: {}  with no time of report", s.position_ms),
            }
            if quiet {
                println!("    duration_ms: {:?}", s.track.as_ref().and_then(|t| t.duration_ms));
                continue;
            }
            match s.track {
                Some(t) => println!(
                    "    title: {:?}  artist: {:?}  album: {:?}  duration_ms: {:?}  position_ms: {}  artwork bytes: {} (sum {})",
                    t.title,
                    t.artist,
                    t.album,
                    t.duration_ms,
                    s.position_ms,
                    t.artwork.as_ref().map_or(0, |a| a.len()),
                    t.artwork.as_ref().map_or(0, |a| a.iter().map(|b| *b as u64).sum::<u64>())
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
