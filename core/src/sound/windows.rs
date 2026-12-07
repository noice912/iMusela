//! What Windows says about the speakers and Equalizer APO. Only reads: no
//! setting of Windows or of any device is changed here.

use std::path::PathBuf;

use wasapi::{DeviceEnumerator, Direction};
use windows::core::HSTRING;
use windows::Win32::Foundation::ERROR_SUCCESS;
use windows::Win32::System::Registry::{
    RegCloseKey, RegEnumKeyExW, RegEnumValueW, RegGetValueW, RegOpenKeyExW, HKEY, HKEY_LOCAL_MACHINE, KEY_READ,
    REG_MULTI_SZ, REG_SZ, REG_VALUE_TYPE, RRF_RT_REG_SZ,
};

use super::{apo, is_virtual_name, Output};

const APO_KEY: &str = r"SOFTWARE\EqualizerAPO";
const RENDER_KEY: &str = r"SOFTWARE\Microsoft\Windows\CurrentVersion\MMDevices\Audio\Render";

/// Equalizer APO, when it is installed.
#[derive(Clone, Debug, PartialEq)]
pub struct Apo {
    /// Where its `config.txt` is.
    pub config_dir: PathBuf,
    /// The playback devices it works on (endpoint ids, lower case).
    pub attached: Vec<String>,
}

impl Apo {
    pub fn is_attached(&self, endpoint_id: &str) -> bool {
        let id = endpoint_id.to_ascii_lowercase();
        self.attached.contains(&id)
    }
}

/// Equalizer APO, found in the registry with its config folder there; None
/// when it is not installed.
pub fn find_apo() -> Option<Apo> {
    let install = string_value(APO_KEY, "InstallPath").map(PathBuf::from);
    let config = string_value(APO_KEY, "ConfigPath")
        .map(PathBuf::from)
        .or_else(|| install.as_ref().map(|dir| dir.join("config")))?;
    config.is_dir().then(|| Apo { config_dir: config, attached: attached_devices() })
}

/// A text value under HKLM.
fn string_value(key: &str, name: &str) -> Option<String> {
    let key = HSTRING::from(key);
    let name = HSTRING::from(name);
    let mut size = 0_u32;
    unsafe {
        if RegGetValueW(HKEY_LOCAL_MACHINE, &key, &name, RRF_RT_REG_SZ, None, None, Some(&mut size)) != ERROR_SUCCESS {
            return None;
        }
        let mut buffer = vec![0_u16; (size as usize).div_ceil(2)];
        if RegGetValueW(
            HKEY_LOCAL_MACHINE,
            &key,
            &name,
            RRF_RT_REG_SZ,
            None,
            Some(buffer.as_mut_ptr().cast()),
            Some(&mut size),
        ) != ERROR_SUCCESS
        {
            return None;
        }
        let text = String::from_utf16_lossy(&buffer);
        let text = text.trim_end_matches('\0').trim().trim_matches('"').to_string();
        (!text.is_empty()).then_some(text)
    }
}

/// A key under HKLM, open for reading, closed when dropped.
struct Key(HKEY);

impl Key {
    fn open(path: &str) -> Option<Key> {
        let mut key = HKEY::default();
        let path = HSTRING::from(path);
        unsafe { (RegOpenKeyExW(HKEY_LOCAL_MACHINE, &path, None, KEY_READ, &mut key) == ERROR_SUCCESS).then_some(Key(key)) }
    }

    fn subkeys(&self) -> Vec<String> {
        let mut names = Vec::new();
        for index in 0.. {
            let mut name = [0_u16; 256];
            let mut length = name.len() as u32;
            let found = unsafe {
                RegEnumKeyExW(self.0, index, Some(windows::core::PWSTR(name.as_mut_ptr())), &mut length, None, None, None, None)
            };
            if found != ERROR_SUCCESS {
                break;
            }
            names.push(String::from_utf16_lossy(&name[..length as usize]));
        }
        names
    }

    /// Each text value's name and text (a list's lines joined).
    fn texts(&self) -> Vec<(String, String)> {
        let mut values = Vec::new();
        for index in 0.. {
            let mut name = [0_u16; 512];
            let mut name_length = name.len() as u32;
            let mut kind = 0_u32;
            let mut data = vec![0_u8; 4096];
            let mut data_length = data.len() as u32;
            let found = unsafe {
                RegEnumValueW(
                    self.0,
                    index,
                    Some(windows::core::PWSTR(name.as_mut_ptr())),
                    &mut name_length,
                    None,
                    Some(&mut kind),
                    Some(data.as_mut_ptr()),
                    Some(&mut data_length),
                )
            };
            if found != ERROR_SUCCESS {
                // ERROR_MORE_DATA for one big value: skip it, keep going.
                if found.0 == 234 {
                    continue;
                }
                break;
            }
            let kind = REG_VALUE_TYPE(kind);
            if kind != REG_SZ && kind != REG_MULTI_SZ {
                continue;
            }
            let wide: Vec<u16> =
                data[..data_length as usize].as_chunks::<2>().0.iter().map(|pair| u16::from_le_bytes(*pair)).collect();
            let text = String::from_utf16_lossy(&wide).replace('\0', "\n");
            values.push((String::from_utf16_lossy(&name[..name_length as usize]), text));
        }
        values
    }
}

impl Drop for Key {
    fn drop(&mut self) {
        unsafe {
            let _ = RegCloseKey(self.0);
        }
    }
}

/// The playback devices whose effects name Equalizer APO's, as endpoint ids.
fn attached_devices() -> Vec<String> {
    let Some(render) = Key::open(RENDER_KEY) else {
        return Vec::new();
    };
    render
        .subkeys()
        .into_iter()
        .filter(|guid| {
            Key::open(&format!(r"{RENDER_KEY}\{guid}\FxProperties")).is_some_and(|fx| {
                fx.texts().iter().any(|(name, value)| apo::names_equalizer_apo(name, value))
            })
        })
        .filter_map(|guid| apo::device_selector(&guid))
        .map(|guid| format!("{{0.0.0.00000000}}.{guid}"))
        .collect()
}

/// Runs `read` on a thread of its own with COM started there.
fn with_com<T: Send>(read: impl FnOnce() -> T + Send) -> T {
    std::thread::scope(|scope| {
        scope
            .spawn(|| {
                let _ = wasapi::initialize_mta();
                read()
            })
            .join()
            .expect("the device list's thread")
    })
}

/// The playback devices that are on now.
pub fn outputs() -> Vec<Output> {
    with_com(|| {
        let Ok(devices) = DeviceEnumerator::new().and_then(|e| e.get_device_collection(Direction::Render)) else {
            return Vec::new();
        };
        let count = devices.get_nbr_devices().unwrap_or(0);
        (0..count)
            .filter_map(|index| {
                let device = devices.get_device_at_index(index).ok()?;
                let id = device.get_id().ok()?.to_ascii_lowercase();
                let name = device.get_friendlyname().unwrap_or_default();
                let format = device.get_iaudioclient().ok()?.get_mixformat().ok()?;
                Some(Output {
                    virtual_device: is_virtual_name(&name),
                    id,
                    name,
                    channels: format.get_nchannels(),
                    rate: format.get_samplespersec(),
                })
            })
            .collect()
    })
}

/// Windows' default playback device now.
pub fn default_output() -> Option<String> {
    with_com(|| {
        DeviceEnumerator::new()
            .and_then(|e| e.get_default_device(Direction::Render))
            .and_then(|device| device.get_id())
            .ok()
            .map(|id| id.to_ascii_lowercase())
    })
}
