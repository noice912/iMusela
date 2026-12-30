//! How loud one app plays: the volume Windows keeps for each app (its own
//! slider in the volume mixer), read and set for every sound the app makes,
//! on every speaker. Nothing of the system's own volume changes.

/// A volume as a page gives it, made safe: 0 to 1, and `None` for nonsense.
pub fn level(asked: f64) -> Option<f32> {
    asked.is_finite().then(|| asked.clamp(0.0, 1.0) as f32)
}

/// How loud an app plays, and whether it is muted.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize)]
pub struct AppVolume {
    /// 0 to 1, as the volume mixer has it.
    pub level: f32,
    pub muted: bool,
}

/// One app's sounds put together: the loudest of them, muted only if all are.
pub fn together(sounds: &[AppVolume]) -> Option<AppVolume> {
    let loudest = sounds.iter().map(|sound| sound.level).fold(None, |most: Option<f32>, level| Some(most.map_or(level, |most| most.max(level))))?;
    Some(AppVolume { level: loudest, muted: sounds.iter().all(|sound| sound.muted) })
}

#[cfg(windows)]
pub use self::windows::{app_volume, set_app_volume};
#[cfg(target_os = "macos")]
pub use self::macos::{app_volume, set_app_volume};

/// A Mac has no volume of its own for each app, but Music and Spotify have
/// one, which they let others read and set. Neither knows "muted": it is put
/// at nothing, and what it was is kept.
#[cfg(target_os = "macos")]
mod macos {
    use super::AppVolume;
    use crate::media::macos::{remember_volume, remembered_volume, set_volume, volume};

    /// `id` is the player's session (its bundle id).
    pub fn app_volume(id: &str) -> Result<Option<AppVolume>, String> {
        Ok(volume(id)?.map(|now| match now {
            0 => AppVolume { level: f32::from(remembered_volume(id).unwrap_or(0)) / 100.0, muted: true },
            now => AppVolume { level: f32::from(now) / 100.0, muted: false },
        }))
    }

    pub fn set_app_volume(id: &str, wanted: AppVolume) -> Result<Option<AppVolume>, String> {
        let level = (wanted.level * 100.0).round() as u8;
        remember_volume(id, level);
        set_volume(id, if wanted.muted { 0 } else { level })?;
        app_volume(id)
    }
}

#[cfg(windows)]
mod windows {
    use std::collections::HashSet;

    use windows::core::Interface;
    use windows::Win32::Media::Audio::{
        eRender, IAudioSessionControl2, IAudioSessionManager2, IMMDeviceEnumerator, ISimpleAudioVolume, MMDeviceEnumerator,
        DEVICE_STATE_ACTIVE,
    };
    use windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, CoUninitialize, CLSCTX_ALL, COINIT_MULTITHREADED};

    use super::{together, AppVolume};
    use crate::audio::windows::processes_named;

    /// How loud the program `exe` plays; `None` while it has no sound open.
    pub fn app_volume(exe: &str) -> Result<Option<AppVolume>, String> {
        let mut sounds = Vec::new();
        each_sound(exe, |volume| unsafe {
            let level = volume.GetMasterVolume().map_err(|error| error.to_string())?;
            let muted = volume.GetMute().map_err(|error| error.to_string())?.as_bool();
            sounds.push(AppVolume { level, muted });
            Ok(())
        })?;
        Ok(together(&sounds))
    }

    /// Sets how loud the program `exe` plays (and whether it is muted), for
    /// all its sounds; then how loud it plays, `None` with no sound open.
    pub fn set_app_volume(exe: &str, wanted: AppVolume) -> Result<Option<AppVolume>, String> {
        each_sound(exe, |volume| unsafe {
            volume.SetMasterVolume(wanted.level, std::ptr::null()).map_err(|error| error.to_string())?;
            volume.SetMute(wanted.muted, std::ptr::null()).map_err(|error| error.to_string())
        })?;
        app_volume(exe)
    }

    /// Calls `act` with the volume of each sound the program `exe` has open,
    /// on every speaker, in a thread of its own so COM is its own there.
    fn each_sound(exe: &str, mut act: impl FnMut(&ISimpleAudioVolume) -> Result<(), String> + Send) -> Result<(), String> {
        let ids: HashSet<u32> = processes_named(exe).into_iter().map(|(id, _)| id).collect();
        if ids.is_empty() {
            return Ok(());
        }
        std::thread::scope(|scope| {
            scope
                .spawn(|| unsafe {
                    let started = CoInitializeEx(None, COINIT_MULTITHREADED);
                    let done = visit(&ids, &mut act);
                    if started.is_ok() {
                        CoUninitialize();
                    }
                    done
                })
                .join()
                .map_err(|_| "the app's volume could not be reached".to_string())?
        })
    }

    unsafe fn visit(ids: &HashSet<u32>, act: &mut impl FnMut(&ISimpleAudioVolume) -> Result<(), String>) -> Result<(), String> {
        let speakers: IMMDeviceEnumerator =
            CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).map_err(|error| error.to_string())?;
        let devices = speakers.EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE).map_err(|error| error.to_string())?;
        for at in 0..devices.GetCount().map_err(|error| error.to_string())? {
            let Ok(device) = devices.Item(at) else { continue };
            let Ok(manager) = device.Activate::<IAudioSessionManager2>(CLSCTX_ALL, None) else { continue };
            let Ok(sounds) = manager.GetSessionEnumerator() else { continue };
            for index in 0..sounds.GetCount().unwrap_or(0) {
                let Ok(sound) = sounds.GetSession(index) else { continue };
                let Ok(sound) = sound.cast::<IAudioSessionControl2>() else { continue };
                if !sound.GetProcessId().is_ok_and(|id| ids.contains(&id)) {
                    continue;
                }
                if let Ok(volume) = sound.cast::<ISimpleAudioVolume>() {
                    act(&volume)?;
                }
            }
        }
        Ok(())
    }
}
