//! Whether the user's clock is a 24-hour one, as chosen in Windows (Settings >
//! Time & language > Language & region > Regional format). Pure, apart from
//! reading that choice.

/// Whether a Windows time format ("HH:mm", "h:mm tt") counts the hours to 24.
/// In Windows' formats "H" is the 24-hour hour and "h" the 12-hour one; text
/// in quotes is shown as it is.
pub fn is_24_hour(format: &str) -> bool {
    let mut quoted = false;
    for c in format.chars() {
        match c {
            '\'' | '"' => quoted = !quoted,
            'H' if !quoted => return true,
            'h' if !quoted => return false,
            _ => {}
        }
    }
    false
}

/// The short time format chosen in Windows, if it can be read.
#[cfg(windows)]
pub fn windows_time_format() -> Option<String> {
    use windows::core::HSTRING;
    use windows::Win32::Foundation::ERROR_SUCCESS;
    use windows::Win32::System::Registry::{RegGetValueW, HKEY_CURRENT_USER, RRF_RT_REG_SZ};

    let mut buffer = vec![0u16; 128];
    let mut size = (buffer.len() * 2) as u32;
    let read = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            &HSTRING::from(r"Control Panel\International"),
            &HSTRING::from("sShortTime"),
            RRF_RT_REG_SZ,
            None,
            Some(buffer.as_mut_ptr().cast()),
            Some(&mut size),
        )
    };
    if read != ERROR_SUCCESS {
        return None;
    }
    let length = (size as usize / 2).saturating_sub(1).min(buffer.len());
    Some(String::from_utf16_lossy(&buffer[..length]))
}

/// Whether the clock should count to 24, as Windows does; 12 when unknown.
pub fn uses_24_hours() -> bool {
    #[cfg(windows)]
    return windows_time_format().is_some_and(|format| is_24_hour(&format));
    #[cfg(target_os = "macos")]
    return crate::mac::uses_24_hours();
    #[cfg(not(any(windows, target_os = "macos")))]
    false
}
