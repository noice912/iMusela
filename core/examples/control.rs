//! Presses a player's buttons through Windows, to try `WindowsMediaControl`.
//!
//!   cargo run -p app-core --example control -- <part of the player's id> <command> [milliseconds]
//!
//! Commands: play, pause, toggle, next, previous, seek (with milliseconds).
//! With no arguments it lists the players that are running.

#[cfg(windows)]
fn main() {
    use app_core::media::windows::{WindowsMediaControl, WindowsMediaSource};
    use app_core::media::{Command, MediaControl, MediaSource};

    let args: Vec<String> = std::env::args().skip(1).collect();
    let sessions = WindowsMediaSource::new().sessions();
    let (Some(part), Some(name)) = (args.first(), args.get(1)) else {
        for session in &sessions {
            println!("{} (playing: {})", session.id, session.playing);
        }
        return;
    };
    let Some(session) = sessions.iter().find(|session| session.id.contains(part.as_str())) else {
        println!("no player whose id contains \"{part}\"");
        return;
    };
    let Some(command) = Command::named(name, args.get(2).and_then(|ms| ms.parse().ok())) else {
        println!("not a command: {name}");
        return;
    };
    println!("{} <- {command:?}: {:?}", session.id, WindowsMediaControl.send(&session.id, command));
}

#[cfg(not(windows))]
fn main() {}
