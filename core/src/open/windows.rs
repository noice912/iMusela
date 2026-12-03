//! Hands a link to Windows, which starts the app registered for it.

use windows::core::{w, HSTRING};
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

use super::may_open;

/// Opens `link` if it is one this app may open.
pub fn open(link: &str) -> Result<(), String> {
    if !may_open(link) {
        return Err("not a link this app opens".to_string());
    }
    let link = HSTRING::from(link);
    let answer = unsafe { ShellExecuteW(None, w!("open"), &link, None, None, SW_SHOWNORMAL) };
    // The system's answer is a number; above 32 means it worked.
    if answer.0 as usize > 32 {
        Ok(())
    } else {
        Err(format!("the system could not open it ({})", answer.0 as usize))
    }
}

/// Shows `folder` in File Explorer.
pub fn show_folder(folder: &std::path::Path) -> Result<(), String> {
    std::process::Command::new("explorer.exe").arg(folder).spawn().map(|_| ()).map_err(|error| error.to_string())
}
