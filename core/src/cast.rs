//! Casting the big screen to a TV, the way a phone casts a video: Windows
//! connects the TV as a wireless display (Miracast), and the big screen moves
//! onto it. Pure logic: which of the outputs Windows reports is the TV, and
//! whether it still only copies another screen.

/// One output Windows is showing a picture on.
#[derive(Clone, Debug, PartialEq)]
pub struct Output {
    /// The screen it shows (its source): the same as a display's id, such as
    /// `\\.\DISPLAY3`. Two outputs with the same source show the same picture.
    pub source: String,
    /// Connected without a cable, as a TV cast to is.
    pub wireless: bool,
    /// What the display calls itself, such as "Living Room TV"; may be empty.
    pub name: String,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Tv {
    /// No wireless display is connected.
    None,
    /// One is, but it shows a copy of another screen, so it is not yet a
    /// screen of its own that the big screen could fill.
    Copying { name: String },
    /// One is, as a screen of its own: the display with this id.
    Own { id: String, name: String },
}

/// The TV cast to, if any, among `outputs`.
pub fn find_tv(outputs: &[Output]) -> Tv {
    let Some(tv) = outputs.iter().find(|output| output.wireless) else {
        return Tv::None;
    };
    let name = if tv.name.trim().is_empty() { "TV".to_string() } else { tv.name.trim().to_string() };
    let copying = outputs.iter().any(|other| !other.wireless && other.source == tv.source);
    if copying {
        Tv::Copying { name }
    } else {
        Tv::Own { id: tv.source.clone(), name }
    }
}

/// The device id of a monitor, from the path Windows gives for it: for
/// `\\?\DISPLAY#SAM0A7D#3&259d354&0&UID256#{e6f07b5f-...}`, that is
/// `DISPLAY\SAM0A7D\3&259d354&0&UID256`.
pub fn monitor_device_id(path: &str) -> Option<String> {
    let rest = path.strip_prefix(r"\\?\")?;
    let parts: Vec<&str> = rest.split('#').collect();
    if parts.len() < 3 {
        return None;
    }
    // The last part, in braces, names the kind of device, not this one.
    let kept = if parts.last().is_some_and(|last| last.starts_with('{')) { &parts[..parts.len() - 1] } else { &parts[..] };
    Some(kept.join(r"\"))
}

/// Whether a monitor whose parent device has this id is a TV cast to. Some
/// graphics drivers report such a TV as connected by HDMI; what it hangs off
/// says otherwise: Windows' Wi-Fi Direct connection to it, such as
/// `SWD\WiFiDirect\1E:AF:4A:FF:99:DC#Miracast`.
pub fn cast_parent(parent: &str) -> bool {
    let parent = parent.to_ascii_uppercase();
    parent.starts_with(r"SWD\WIFIDIRECT\") || parent.ends_with("#MIRACAST")
}

/// What the big screen shows about casting.
#[derive(Clone, Debug, PartialEq, serde::Serialize)]
#[serde(rename_all = "lowercase", tag = "state")]
pub enum CastState {
    Off,
    /// Asked to cast; waiting for a TV to be picked and connect.
    Looking,
    /// On the TV with this name.
    On { tv: String },
}
