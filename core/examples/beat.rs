//! Listens to an app (or the whole system) and prints one line per second:
//! how many frames arrived, the average level and how many beats landed.
//!
//!   cargo run -p app-core --example beat -- [exe name] [seconds]
//!
//! With no exe name it listens to the whole system's output.

#[cfg(windows)]
fn main() {
    use std::sync::mpsc;
    use std::time::{Duration, Instant};

    use app_core::audio::windows::WindowsAudioTap;
    use app_core::audio::{AudioTap, BeatDetector};
    use app_core::media::{source_app_from_id, Session};

    let mut args = std::env::args().skip(1);
    let exe = args.next().filter(|a| a != "-");
    let seconds: u64 = args.next().and_then(|s| s.parse().ok()).unwrap_or(10);

    let tap = WindowsAudioTap::new();
    let process = exe.as_ref().and_then(|exe| {
        let session = Session {
            id: exe.clone(),
            app: source_app_from_id(exe),
            track: None,
            playing: true,
            position_ms: 0,
        position_stamp_ms: None,
        };
        tap.process_for(&session)
    });
    match (&exe, process) {
        (Some(exe), Some(pid)) => println!("listening to {exe} (process {pid})"),
        (Some(exe), None) => println!("{exe} is not running; listening to the whole system"),
        (None, _) => println!("listening to the whole system"),
    }

    let (tx, rx) = mpsc::channel();
    let rate = tap.start(process, tx).expect("could not start capture");
    let mut detector = BeatDetector::new(rate);
    let started = Instant::now();
    let (mut second, mut frames, mut level, mut beats) = (1u64, 0u32, 0.0f32, 0u32);
    while started.elapsed() < Duration::from_secs(seconds) {
        if let Ok(samples) = rx.recv_timeout(Duration::from_millis(100)) {
            for frame in detector.push(&samples) {
                frames += 1;
                level += frame.level;
                beats += frame.onset as u32;
            }
        }
        if started.elapsed() >= Duration::from_secs(second) {
            let average = if frames > 0 { level / frames as f32 } else { 0.0 };
            println!("second {second:>2}: {frames:>3} frames, level {average:.2}, {beats} beats");
            (second, frames, level, beats) = (second + 1, 0, 0.0, 0);
        }
    }
    tap.stop();
}

#[cfg(not(windows))]
fn main() {}
