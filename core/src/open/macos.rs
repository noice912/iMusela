//! Hands a link to macOS, which starts the app registered for it.

use std::path::Path;
use std::process::Command;

use super::may_open;

/// Opens `link` if it is one this app may open.
pub fn open(link: &str) -> Result<(), String> {
    if !may_open(link) {
        return Err("not a link this app opens".to_string());
    }
    run(Command::new("/usr/bin/open").arg("-u").arg(link))
}

/// Shows `folder` in the Finder.
pub fn show_folder(folder: &Path) -> Result<(), String> {
    run(Command::new("/usr/bin/open").arg("-R").arg(folder))
}

/// Opens System Settings at Displays, where a TV is picked (AirPlay).
pub fn show_displays() -> Result<(), String> {
    run(Command::new("/usr/bin/open").arg("x-apple.systempreferences:com.apple.Displays-Settings.extension"))
}

fn run(command: &mut Command) -> Result<(), String> {
    let done = command.output().map_err(|error| error.to_string())?;
    if done.status.success() {
        Ok(())
    } else {
        Err(String::from_utf8_lossy(&done.stderr).trim().to_string())
    }
}
