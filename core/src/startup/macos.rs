//! Opening when the user signs in to the Mac: one small file in their own
//! LaunchAgents folder, which also shows under Login Items in System Settings.

use std::io;
use std::path::{Path, PathBuf};

const LABEL: &str = "dev.appname.desktop";

fn file_in(home: &Path) -> PathBuf {
    home.join("Library/LaunchAgents").join(format!("{LABEL}.plist"))
}

fn home() -> Option<PathBuf> {
    std::env::var_os("HOME").map(PathBuf::from).filter(|home| home.is_absolute())
}

fn escaped(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

/// What the file says: open this program once at sign-in, and leave it be.
pub fn agent(exe: &Path) -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>Label</key>
    <string>{LABEL}</string>
    <key>ProgramArguments</key>
    <array>
        <string>{}</string>
    </array>
    <key>RunAtLoad</key>
    <true/>
    <key>ProcessType</key>
    <string>Interactive</string>
</dict>
</plist>
"#,
        escaped(&exe.to_string_lossy())
    )
}

/// Whether this program opens at sign-in.
pub fn enabled(exe: &Path) -> bool {
    home().is_some_and(|home| enabled_in(&home, exe))
}

pub fn enabled_in(home: &Path, exe: &Path) -> bool {
    std::fs::read_to_string(file_in(home)).is_ok_and(|text| text == agent(exe))
}

/// Switches opening at sign-in. Nothing starts or stops now.
pub fn set(exe: &Path, on: bool) -> io::Result<()> {
    set_in(&home().ok_or(io::ErrorKind::NotFound)?, exe, on)
}

pub fn set_in(home: &Path, exe: &Path, on: bool) -> io::Result<()> {
    let file = file_in(home);
    if on {
        if let Some(folder) = file.parent() {
            std::fs::create_dir_all(folder)?;
        }
        return std::fs::write(file, agent(exe));
    }
    match std::fs::remove_file(file) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
        _ => Ok(()),
    }
}
