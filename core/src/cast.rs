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
