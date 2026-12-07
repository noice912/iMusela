//! Equalizer APO's text: iMusela's own file, the one line it keeps in
//! Equalizer APO's `config.txt`, and reading RigControl's file. No files are
//! touched here. The syntax is Equalizer APO's configuration reference
//! (Device, Channel, Preamp, Filter, Copy, Convolution, Include).

use super::{
    default_bands, Band, EqMode, Filter, FilterKind, Fx, THIRD_OCTAVE, THIRD_OCTAVE_Q,
};

/// iMusela's file in Equalizer APO's config folder.
pub const FILE_NAME: &str = "iMusela.txt";
/// Ambience's impulse, next to it.
pub const AMBIENCE_FILE: &str = "iMusela-ambience.wav";
/// Equalizer APO's own file.
pub const CONFIG_FILE: &str = "config.txt";
/// RigControl's file, read only.
pub const RIGCONTROL_FILE: &str = "AudioController.txt";
/// The line kept, once, in `config.txt`.
pub const INCLUDE_LINE: &str = "Include: iMusela.txt";

const HEADER: &str = "# Written by iMusela from its Sound settings - edits here are overwritten.";
const NEWLINE: &str = "\r\n";

/// Equalizer APO's two effects, as a device's effect properties name them.
const PRE_MIX: &str = "{EACD2258-FCAC-4FF4-B36D-419E924A6D79}";
const POST_MIX: &str = "{EC1CC9CE-FAED-4822-828A-82A81A6F018F}";
/// The property set of a device's effect properties that name its effects.
const FX_PROPERTY_SET: &str = "{d04e05a6-594b-4fb6-a80d-01af5eed7d1d}";

/// The whole file: scoped to one device, every channel, the preamp, one
/// filter per band that is not flat, the effects' filters, Surround (stereo
/// devices only) and Ambience, then the scope reset. CRLF line endings.
pub fn generate(fx: &Fx, selector: &str, channels: u16) -> String {
    let mut text = String::new();
    let mut line = |words: &str| {
        text.push_str(words);
        text.push_str(NEWLINE);
    };
    line(HEADER);
    line(&format!("Device: {}", selector.trim()));
    line("Channel: all");
    line(&format!("Preamp: {} dB", number(fx.auto_preamp_db())));
    for (index, filter) in fx.eq.iter().chain(&fx.effects).enumerate() {
        line(&filter_line(index + 1, filter));
    }
    if channels == 2 && fx.surround_width > 0.0 {
        let wide = factor(1.0 + fx.surround_width);
        let side = factor(fx.surround_width);
        line(&format!("Copy: L={wide}*L+-{side}*R R={wide}*R+-{side}*L"));
    }
    if fx.ambience_wet > 0.0 {
        line(&format!("Convolution: {AMBIENCE_FILE}"));
    }
    line("Device: all");
    text
}

/// The file while nothing is to be applied: no commands at all.
pub fn neutral_text() -> String {
    format!("{HEADER}{NEWLINE}# Neutral: the equaliser is off, so nothing is applied.{NEWLINE}")
}

fn filter_line(number_in_file: usize, filter: &Filter) -> String {
    let kind = match filter.kind {
        FilterKind::Peaking => "PK",
        FilterKind::LowShelf => "LS",
        FilterKind::HighShelf => "HS",
    };
    format!(
        "Filter {number_in_file}: ON {kind} Fc {} Hz Gain {} dB Q {}",
        number(filter.hz),
        number(filter.db),
        factor(filter.q)
    )
}

/// Up to 3 decimals, never "-0".
fn number(value: f64) -> String {
    trimmed(value, 3)
}

/// Up to 4 decimals (Q and factors).
fn factor(value: f64) -> String {
    trimmed(value, 4)
}

fn trimmed(value: f64, places: usize) -> String {
    if value.abs() < 0.5 / 10_f64.powi(places as i32) {
        return "0".into();
    }
    let text = format!("{value:.places$}");
    let text = text.trim_end_matches('0').trim_end_matches('.');
    text.to_string()
}

/// The `Device:` pattern for a Windows endpoint id such as
/// `{0.0.0.00000000}.{9a828b4a-…}`: its GUID in braces, lower case (a bare
/// GUID does not match in Equalizer APO). None when there is no GUID.
pub fn device_selector(endpoint_id: &str) -> Option<String> {
    let id = endpoint_id.trim();
    let guid = match id.rfind("}.{") {
        Some(at) => &id[at + 2..],
        None => id,
    };
    let bare = guid.strip_prefix('{').and_then(|g| g.strip_suffix('}')).unwrap_or(guid);
    let groups: Vec<&str> = bare.split('-').collect();
    let lengths = [8, 4, 4, 4, 12];
    let valid = groups.len() == lengths.len()
        && groups.iter().zip(lengths).all(|(group, length)| {
            group.len() == length && group.chars().all(|c| c.is_ascii_hexdigit())
        });
    valid.then(|| format!("{{{}}}", bare.to_ascii_lowercase()))
}

/// Whether a device's effect property names Equalizer APO's effect.
pub fn names_equalizer_apo(value_name: &str, value: &str) -> bool {
    let name = value_name.trim().to_ascii_lowercase();
    if !name.starts_with(&format!("{FX_PROPERTY_SET},")) {
        return false;
    }
    let value = value.to_ascii_uppercase();
    value.contains(PRE_MIX) || value.contains(POST_MIX)
}

/// Whether `line` is an uncommented `Include:` of `file` (spacing and
/// letter case aside).
fn is_include_of(line: &str, file: &str) -> bool {
    let line = line.trim();
    if !line.get(..7).is_some_and(|word| word.eq_ignore_ascii_case("include")) {
        return false;
    }
    let after = &line[7..];
    let Some(colon) = after.find(':') else {
        return false;
    };
    after[..colon].trim().is_empty() && after[colon + 1..].trim().eq_ignore_ascii_case(file)
}

/// Whether `config.txt` loads `file`.
pub fn includes(config: &str, file: &str) -> bool {
    config.lines().any(|line| is_include_of(line, file))
}

/// `config.txt` with exactly one `Include: iMusela.txt`: added (with the
/// file's own line ending) when missing, extra copies taken out, every other
/// byte kept. None when nothing needs to change.
pub fn ensure_include(config: &str) -> Option<String> {
    let newline = if config.contains("\r\n") {
        "\r\n"
    } else if config.contains('\n') {
        "\n"
    } else {
        "\r\n"
    };
    let mut found = 0;
    let mut kept = String::with_capacity(config.len() + INCLUDE_LINE.len() + 2);
    for line in config.split_inclusive('\n') {
        if is_include_of(line, FILE_NAME) {
            found += 1;
            if found > 1 {
                continue;
            }
        }
        kept.push_str(line);
    }
    if found == 1 {
        return None;
    }
    if found == 0 {
        if !kept.is_empty() && !kept.ends_with('\n') {
            kept.push_str(newline);
        }
        kept.push_str(INCLUDE_LINE);
        kept.push_str(newline);
    }
    Some(kept)
}

/// Whether an Equalizer APO file does anything: a filter, a copy or a
/// convolution that is not commented out.
pub fn is_active(text: &str) -> bool {
    text.lines().map(str::trim).any(|line| {
        let lower = line.to_ascii_lowercase();
        lower.starts_with("filter") || lower.starts_with("copy:") || lower.starts_with("convolution:")
    })
}

/// RigControl's equaliser, as read from its file.
#[derive(Clone, Debug, PartialEq)]
pub struct Imported {
    pub mode: EqMode,
    pub bands: Vec<Band>,
    pub third_octave: Vec<f32>,
    /// It has effects too, which cannot be read back.
    pub has_effects: bool,
}

/// RigControl's equaliser from its file: the peaking filters before its
/// first shelf (its effects come after its bands). As 31 bands when they all
/// sit on the third-octave series with its Q, else on the 10 bands, each
/// filter taking the nearest free band. None when it has no bands.
pub fn read_rigcontrol(text: &str) -> Option<Imported> {
    let mut peaks: Vec<(f64, f64, f64)> = Vec::new();
    let mut has_effects = false;
    for line in text.lines().map(str::trim) {
        let lower = line.to_ascii_lowercase();
        if lower.starts_with("copy:") || lower.starts_with("convolution:") {
            has_effects = true;
            continue;
        }
        let Some((kind, hz, db, q)) = parse_filter(line) else {
            continue;
        };
        match kind {
            FilterKind::Peaking if !has_effects => peaks.push((hz, db, q)),
            _ => has_effects = true,
        }
    }
    if peaks.is_empty() {
        return None;
    }
    let on_series = |hz: f64| THIRD_OCTAVE.iter().position(|centre| (centre - hz).abs() < 0.01);
    let third = peaks.iter().all(|&(hz, _, q)| (q - THIRD_OCTAVE_Q).abs() < 0.001 && on_series(hz).is_some());
    let mut third_octave = vec![0.0; THIRD_OCTAVE.len()];
    let mut bands = default_bands();
    let mode = if third {
        for &(hz, db, _) in &peaks {
            if let Some(index) = on_series(hz) {
                third_octave[index] = super::clamp_gain(db as f32);
            }
        }
        EqMode::ThirtyOne
    } else {
        let mut taken = [false; 10];
        for &(hz, db, _) in &peaks {
            let nearest = (0..bands.len())
                .filter(|&index| !taken[index])
                .min_by(|&a, &b| {
                    let distance = |index: usize| (hz / super::TEN_BAND_DEFAULTS[index]).ln().abs();
                    distance(a).total_cmp(&distance(b))
                });
            if let Some(index) = nearest {
                taken[index] = true;
                bands[index] = Band { hz: hz.round(), db: super::clamp_gain(db as f32) };
            }
        }
        EqMode::Ten
    };
    Some(Imported { mode, bands, third_octave, has_effects })
}

/// `Filter n: ON PK Fc 1000 Hz Gain 6 dB Q 1`, as its parts.
fn parse_filter(line: &str) -> Option<(FilterKind, f64, f64, f64)> {
    let (head, rest) = line.split_once(':')?;
    if !head.trim().to_ascii_lowercase().starts_with("filter") {
        return None;
    }
    let words: Vec<&str> = rest.split_whitespace().collect();
    if !words.first()?.eq_ignore_ascii_case("on") {
        return None;
    }
    let kind = match words.get(1)?.to_ascii_uppercase().as_str() {
        "PK" | "PEQ" => FilterKind::Peaking,
        "LS" | "LSC" => FilterKind::LowShelf,
        "HS" | "HSC" => FilterKind::HighShelf,
        _ => return None,
    };
    let after = |key: &str| -> Option<f64> {
        let at = words.iter().position(|word| word.eq_ignore_ascii_case(key))?;
        words.get(at + 1)?.parse().ok()
    };
    Some((kind, after("Fc")?, after("Gain")?, after("Q").unwrap_or(1.0)))
}
