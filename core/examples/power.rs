//! Prints the power facts now, then again whenever they change.
//! Usage: power.exe [seconds, default 30]

#[cfg(windows)]
fn main() {
    use std::sync::mpsc::channel;
    use std::time::{Duration, Instant};

    use app_core::power::windows::WindowsPowerSource;
    use app_core::power::PowerSource;

    let seconds: u64 = std::env::args().nth(1).and_then(|arg| arg.parse().ok()).unwrap_or(30);
    let source = WindowsPowerSource::new();
    println!("read once: {:?}", source.facts());

    let (tx, rx) = channel();
    source.subscribe(tx);
    let start = Instant::now();
    while let Some(left) = Duration::from_secs(seconds).checked_sub(start.elapsed()) {
        match rx.recv_timeout(left) {
            Ok(facts) => println!("{} ms: {:?}", start.elapsed().as_millis(), facts),
            Err(_) => break,
        }
    }
}

#[cfg(not(windows))]
fn main() {}
