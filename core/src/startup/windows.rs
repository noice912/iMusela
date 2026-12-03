//! The user's own list of programs that start with Windows (the `Run` key
//! under the current user). Nothing outside it is touched.

use std::io;
use std::path::Path;

use windows::core::{HSTRING, PCWSTR};
use windows::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_SUCCESS, WIN32_ERROR};
use windows::Win32::System::Registry::{
    RegDeleteKeyValueW, RegGetValueW, RegSetKeyValueW, HKEY_CURRENT_USER, REG_SZ, RRF_RT_REG_SZ,
};

use super::{is_ours, run_command, RUN_NAME};

const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";

fn fail(error: WIN32_ERROR) -> io::Error {
    io::Error::from_raw_os_error(error.0 as i32)
}

/// Whether this program starts with Windows.
pub fn enabled(exe: &Path) -> bool {
    let mut buffer = vec![0u16; 1024];
    let mut size = (buffer.len() * 2) as u32;
    let read = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            &HSTRING::from(RUN),
            &HSTRING::from(RUN_NAME),
            RRF_RT_REG_SZ,
            None,
            Some(buffer.as_mut_ptr().cast()),
            Some(&mut size),
        )
    };
    if read != ERROR_SUCCESS {
        return false;
    }
    let length = (size as usize / 2).saturating_sub(1).min(buffer.len());
    is_ours(&String::from_utf16_lossy(&buffer[..length]), exe)
}

/// Starts this program with Windows, or stops it.
pub fn set(exe: &Path, on: bool) -> io::Result<()> {
    let key = HSTRING::from(RUN);
    let name = HSTRING::from(RUN_NAME);
    if on {
        let value: Vec<u16> = run_command(exe).encode_utf16().chain([0]).collect();
        let written = unsafe {
            RegSetKeyValueW(
                HKEY_CURRENT_USER,
                &key,
                &name,
                REG_SZ.0,
                Some(value.as_ptr().cast()),
                (value.len() * 2) as u32,
            )
        };
        if written != ERROR_SUCCESS {
            return Err(fail(written));
        }
    } else {
        let removed = unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, &key, PCWSTR(name.as_ptr())) };
        if removed != ERROR_SUCCESS && removed != ERROR_FILE_NOT_FOUND {
            return Err(fail(removed));
        }
    }
    Ok(())
}
