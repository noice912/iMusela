//! The Sound sheet's rules: bands, effects, presets, Equalizer APO's text,
//! the ambience impulse, and reading RigControl's file. Ported from
//! RigControl's Audio Controller tests where they exist.

use app_core::sound::{
    ambience, apo, clamp_frequency, clamp_gain, presets, Band, EqMode, Effects, Fx, Sound,
    TEN_BAND_DEFAULTS, THIRD_OCTAVE,
};

const SELECTOR: &str = "{9a828b4a-e626-46d3-b084-908d7994216b}";
const HEAD: &str = "# Written by iMusela from its Sound settings - edits here are overwritten.\r\n\
Device: {9a828b4a-e626-46d3-b084-908d7994216b}\r\n\
Channel: all\r\n";
const TAIL: &str = "Device: all\r\n";
const INCLUDE: &str = "Include: iMusela.txt";

/// Switched on, 10 flat bands, the given effects and gains.
fn sound(effects: Effects, gains: [f32; 10]) -> Sound {
    let mut sound = Sound { eq_on: true, effects, ..Sound::default() };
    for (band, gain) in sound.bands.iter_mut().zip(gains) {
        band.db = gain;
    }
    sound.normalized()
}

fn gen(sound: &Sound) -> String {
    apo::generate(&Fx::from(sound), SELECTOR, 2)
}

fn effects(bass: u8, fidelity: u8, ambience: u8, surround: u8, dynamic: u8) -> Effects {
    Effects { bass, fidelity, ambience, surround, dynamic }
}

// ---------------------------------------------------------------- bands

#[test]
fn defaults_are_ten_flat_bands_off() {
    let sound = Sound::default();
    assert!(!sound.eq_on);
    assert_eq!(sound.mode, EqMode::Ten);
    let hz: Vec<f64> = sound.bands.iter().map(|b| b.hz).collect();
    assert_eq!(hz, TEN_BAND_DEFAULTS.to_vec());
    assert!(sound.bands.iter().all(|b| b.db == 0.0));
    assert_eq!(sound.third_octave.len(), 31);
    assert_eq!(THIRD_OCTAVE.len(), 31);
    assert_eq!(THIRD_OCTAVE[0], 20.0);
    assert_eq!(THIRD_OCTAVE[30], 20000.0);
}

#[test]
fn gains_are_clamped_and_nan_is_flat() {
    assert_eq!(clamp_gain(30.0), 24.0);
    assert_eq!(clamp_gain(-30.0), -24.0);
    assert_eq!(clamp_gain(f32::NAN), 0.0);
    assert_eq!(clamp_gain(3.5), 3.5);
}

#[test]
fn a_band_stays_between_its_neighbours() {
    let bands = Sound::default().bands;
    assert_eq!(clamp_frequency(&bands, 0, 10.0), 20.0);
    assert_eq!(clamp_frequency(&bands, 1, 20.0), 33.0);
    assert_eq!(clamp_frequency(&bands, 1, 500.0), 124.0);
    assert_eq!(clamp_frequency(&bands, 5, 1000.6), 1001.0);
    assert_eq!(clamp_frequency(&bands, 9, 30000.0), 20000.0);
    assert_eq!(clamp_frequency(&bands, 5, f64::NAN), 1000.0);
}

#[test]
fn normalizing_mends_what_is_broken_and_keeps_what_is_good() {
    let broken = Sound {
        bands: vec![Band { hz: 50.0, db: 99.0 }],
        third_octave: vec![1.0; 3],
        effects: Effects { bass: 250, ..Effects::default() },
        ..Sound::default()
    };
    let mended = broken.normalized();
    assert_eq!(mended.bands.len(), 10);
    assert_eq!(mended.third_octave.len(), 31);
    assert_eq!(mended.third_octave[0], 1.0);
    assert_eq!(mended.effects.bass, 100);

    let mut good = Sound::default();
    good.bands[3].hz = 300.0;
    good.bands[3].db = -4.5;
    assert_eq!(good.clone().normalized(), good);
}

// ---------------------------------------------------------------- the file

#[test]
fn everything_flat_is_the_neutral_scoped_file() {
    assert_eq!(gen(&sound(Effects::default(), [0.0; 10])), format!("{HEAD}Preamp: 0 dB\r\n{TAIL}"));
}

#[test]
fn switched_off_is_the_neutral_scoped_file() {
    let mut s = sound(effects(50, 0, 0, 0, 0), [3.0; 10]);
    s.eq_on = false;
    assert_eq!(gen(&s), format!("{HEAD}Preamp: 0 dB\r\n{TAIL}"));
}

#[test]
fn each_effect_at_0_50_and_100() {
    let cases: [(Effects, &str); 15] = [
        (effects(0, 0, 0, 0, 0), "Preamp: 0 dB\r\n"),
        (effects(50, 0, 0, 0, 0), "Preamp: -6 dB\r\nFilter 1: ON LS Fc 100 Hz Gain 6 dB Q 0.7071\r\n"),
        (effects(100, 0, 0, 0, 0), "Preamp: -12 dB\r\nFilter 1: ON LS Fc 100 Hz Gain 12 dB Q 0.7071\r\n"),
        (effects(0, 0, 0, 0, 0), "Preamp: 0 dB\r\n"),
        (
            effects(0, 50, 0, 0, 0),
            "Preamp: -6 dB\r\nFilter 1: ON HS Fc 6000 Hz Gain 4 dB Q 0.7071\r\nFilter 2: ON PK Fc 12000 Hz Gain 2 dB Q 1\r\n",
        ),
        (
            effects(0, 100, 0, 0, 0),
            "Preamp: -12 dB\r\nFilter 1: ON HS Fc 6000 Hz Gain 8 dB Q 0.7071\r\nFilter 2: ON PK Fc 12000 Hz Gain 4 dB Q 1\r\n",
        ),
        (effects(0, 0, 0, 0, 0), "Preamp: 0 dB\r\n"),
        (
            effects(0, 0, 0, 0, 50),
            "Preamp: -3 dB\r\nFilter 1: ON LS Fc 100 Hz Gain 3 dB Q 0.7071\r\nFilter 2: ON HS Fc 8000 Hz Gain 2 dB Q 0.7071\r\n",
        ),
        (
            effects(0, 0, 0, 0, 100),
            "Preamp: -6 dB\r\nFilter 1: ON LS Fc 100 Hz Gain 6 dB Q 0.7071\r\nFilter 2: ON HS Fc 8000 Hz Gain 4 dB Q 0.7071\r\n",
        ),
        (effects(0, 0, 0, 0, 0), "Preamp: 0 dB\r\n"),
        (effects(0, 0, 0, 50, 0), "Preamp: -1.938 dB\r\nCopy: L=1.25*L+-0.25*R R=1.25*R+-0.25*L\r\n"),
        (effects(0, 0, 0, 100, 0), "Preamp: -3.522 dB\r\nCopy: L=1.5*L+-0.5*R R=1.5*R+-0.5*L\r\n"),
        (effects(0, 0, 0, 0, 0), "Preamp: 0 dB\r\n"),
        (effects(0, 0, 50, 0, 0), "Preamp: 0 dB\r\nConvolution: iMusela-ambience.wav\r\n"),
        (effects(0, 0, 100, 0, 0), "Preamp: 0 dB\r\nConvolution: iMusela-ambience.wav\r\n"),
    ];
    for (levels, body) in cases {
        assert_eq!(gen(&sound(levels, [0.0; 10])), format!("{HEAD}{body}{TAIL}"), "{levels:?}");
    }
}

#[test]
fn all_five_at_50_with_an_eq_in_chain_order() {
    let s = sound(effects(50, 50, 50, 50, 50), [4.0, 3.0, 1.0, -1.0, -2.0, 0.0, 2.0, 3.0, 4.0, 3.0]);
    let expected = format!(
        "{HEAD}Preamp: -13 dB\r\n\
Filter 1: ON PK Fc 32 Hz Gain 4 dB Q 1\r\n\
Filter 2: ON PK Fc 64 Hz Gain 3 dB Q 1\r\n\
Filter 3: ON PK Fc 125 Hz Gain 1 dB Q 1\r\n\
Filter 4: ON PK Fc 250 Hz Gain -1 dB Q 1\r\n\
Filter 5: ON PK Fc 500 Hz Gain -2 dB Q 1\r\n\
Filter 6: ON PK Fc 2000 Hz Gain 2 dB Q 1\r\n\
Filter 7: ON PK Fc 4000 Hz Gain 3 dB Q 1\r\n\
Filter 8: ON PK Fc 8000 Hz Gain 4 dB Q 1\r\n\
Filter 9: ON PK Fc 16000 Hz Gain 3 dB Q 1\r\n\
Filter 10: ON LS Fc 100 Hz Gain 6 dB Q 0.7071\r\n\
Filter 11: ON HS Fc 6000 Hz Gain 4 dB Q 0.7071\r\n\
Filter 12: ON PK Fc 12000 Hz Gain 2 dB Q 1\r\n\
Filter 13: ON LS Fc 100 Hz Gain 3 dB Q 0.7071\r\n\
Filter 14: ON HS Fc 8000 Hz Gain 2 dB Q 0.7071\r\n\
Copy: L=1.25*L+-0.25*R R=1.25*R+-0.25*L\r\n\
Convolution: iMusela-ambience.wav\r\n{TAIL}"
    );
    assert_eq!(gen(&s), expected);
}

#[test]
fn surround_is_left_out_on_a_device_that_is_not_stereo() {
    let s = sound(effects(0, 0, 0, 50, 0), [0.0; 10]);
    let text = apo::generate(&Fx::from(&s), SELECTOR, 6);
    assert!(!text.contains("Copy:"));
}

#[test]
fn thirty_one_bands_use_the_third_octave_series() {
    let mut s = Sound { eq_on: true, mode: EqMode::ThirtyOne, ..Sound::default() };
    s.third_octave[17] = -3.5; // 1000 Hz
    let text = gen(&s.normalized());
    assert!(text.contains("Filter 1: ON PK Fc 1000 Hz Gain -3.5 dB Q 4.32\r\n"), "{text}");
    assert!(text.contains("Preamp: 0 dB\r\n"));
}

#[test]
fn edited_band_frequencies_are_written() {
    let mut s = sound(Effects::default(), [0.0; 10]);
    s.bands[5] = Band { hz: 1234.0, db: 2.25 };
    assert!(gen(&s).contains("Filter 1: ON PK Fc 1234 Hz Gain 2.25 dB Q 1\r\n"));
}

#[test]
fn the_neutral_text_has_no_commands() {
    let text = apo::neutral_text();
    assert!(text.starts_with("# Written by iMusela"));
    assert!(text.lines().all(|line| line.starts_with('#')), "{text}");
}

#[test]
fn a_device_is_chosen_by_its_endpoint_guid_in_braces() {
    let id = "{0.0.0.00000000}.{9a828b4a-e626-46d3-b084-908d7994216b}";
    assert_eq!(apo::device_selector(id).as_deref(), Some(SELECTOR));
    assert_eq!(apo::device_selector(&id.to_uppercase()).as_deref(), Some(SELECTOR));
    assert_eq!(apo::device_selector(SELECTOR).as_deref(), Some(SELECTOR));
    assert_eq!(apo::device_selector(""), None);
    assert_eq!(apo::device_selector("Headphones (Crusher ANC 2)"), None);
}

#[test]
fn equalizer_apo_is_found_in_a_device_s_effect_properties() {
    let cases = [
        ("{d04e05a6-594b-4fb6-a80d-01af5eed7d1d},5", "{EACD2258-FCAC-4FF4-B36D-419E924A6D79}", true),
        ("{d04e05a6-594b-4fb6-a80d-01af5eed7d1d},6", "{EC1CC9CE-FAED-4822-828A-82A81A6F018F}", true),
        ("{D04E05A6-594B-4FB6-A80D-01AF5EED7D1D},1", "{eacd2258-fcac-4ff4-b36d-419e924a6d79}", true),
        ("{d04e05a6-594b-4fb6-a80d-01af5eed7d1d},5", "{C9453E73-8C5C-4463-9984-AF8BAB2F5447}", false),
        ("{1da5d803-d492-4edd-8c23-e0c0ffee7f0e},5", "{EACD2258-FCAC-4FF4-B36D-419E924A6D79}", false),
    ];
    for (name, value, expected) in cases {
        assert_eq!(apo::names_equalizer_apo(name, value), expected, "{name} {value}");
    }
}

// ---------------------------------------------------------------- config.txt

#[test]
fn the_include_is_added_once_and_then_left_alone() {
    let current = "# Neutral\r\nPreamp: 0 dB\r\n";
    let updated = apo::ensure_include(current).expect("changed");
    assert_eq!(updated, format!("{current}{INCLUDE}\r\n"));
    assert_eq!(apo::ensure_include(&updated), None);
}

#[test]
fn every_other_line_is_kept_rigcontrol_s_include_too() {
    let original = "Preamp: -6 dB\r\nInclude: AudioController.txt\r\nGraphicEQ: 25 0; 40 0\r\n";
    assert_eq!(apo::ensure_include(original).unwrap(), format!("{original}{INCLUDE}\r\n"));
}

#[test]
fn duplicates_are_removed_keeping_the_first() {
    let text = format!("Preamp: 0 dB\r\n{INCLUDE}\r\n# mine\r\ninclude:imusela.txt\r\n  Include:   iMusela.txt  \r\n");
    assert_eq!(apo::ensure_include(&text).unwrap(), format!("Preamp: 0 dB\r\n{INCLUDE}\r\n# mine\r\n"));
}

#[test]
fn the_file_s_own_line_ending_is_used() {
    assert_eq!(apo::ensure_include("Preamp: 0 dB\n").unwrap(), format!("Preamp: 0 dB\n{INCLUDE}\n"));
    assert_eq!(apo::ensure_include("Preamp: 0 dB").unwrap(), format!("Preamp: 0 dB\r\n{INCLUDE}\r\n"));
    assert_eq!(apo::ensure_include("").unwrap(), format!("{INCLUDE}\r\n"));
}

#[test]
fn lines_that_only_look_like_the_include_do_not_count() {
    for line in ["# Include: iMusela.txt\r\n", "Include: iMusela.txt.bak\r\n", "Include: other\\iMusela.txt\r\n", "Includes: iMusela.txt\r\n"] {
        assert_eq!(apo::ensure_include(line).unwrap(), format!("{line}{INCLUDE}\r\n"), "{line}");
    }
}

#[test]
fn includes_tells_which_files_config_txt_loads() {
    let config = "Preamp: 0 dB\r\n  include :  audiocontroller.TXT \r\n#Include: iMusela.txt\r\n";
    assert!(apo::includes(config, "AudioController.txt"));
    assert!(!apo::includes(config, "iMusela.txt"));
}

// ---------------------------------------------------------------- RigControl

const RIGCONTROL_HEAD: &str = "# Written by Audio Controller from its EQ sliders - edits here are overwritten. Applies to your headset only.\r\n\
Device: {9a828b4a-e626-46d3-b084-908d7994216b}\r\nChannel: all\r\n";

#[test]
fn rigcontrol_s_equaliser_is_read_onto_the_ten_bands() {
    let text = format!(
        "{RIGCONTROL_HEAD}Preamp: -10 dB\r\n\
Filter 1: ON PK Fc 32 Hz Gain 4 dB Q 1\r\n\
Filter 2: ON PK Fc 1100 Hz Gain -2.5 dB Q 1\r\n\
Filter 3: ON LS Fc 100 Hz Gain 6 dB Q 0.7071\r\n\
Filter 4: ON PK Fc 12000 Hz Gain 2 dB Q 1\r\n\
Copy: L=1.25*L+-0.25*R R=1.25*R+-0.25*L\r\nDevice: all\r\n"
    );
    let imported = apo::read_rigcontrol(&text).expect("an equaliser");
    assert_eq!(imported.mode, EqMode::Ten);
    assert_eq!(imported.bands[0], Band { hz: 32.0, db: 4.0 });
    assert_eq!(imported.bands[5], Band { hz: 1100.0, db: -2.5 });
    // The 12 kHz peak after the shelf is Fidelity's, not a band.
    assert!(imported.bands.iter().filter(|b| b.db != 0.0).count() == 2);
    assert!(imported.has_effects);
}

#[test]
fn rigcontrol_s_thirty_one_bands_are_read_as_thirty_one() {
    let text = format!(
        "{RIGCONTROL_HEAD}Preamp: 0 dB\r\nFilter 1: ON PK Fc 31.5 Hz Gain -2 dB Q 4.32\r\nFilter 2: ON PK Fc 1000 Hz Gain 3 dB Q 4.32\r\nDevice: all\r\n"
    );
    let imported = apo::read_rigcontrol(&text).expect("an equaliser");
    assert_eq!(imported.mode, EqMode::ThirtyOne);
    assert_eq!(imported.third_octave[2], -2.0);
    assert_eq!(imported.third_octave[17], 3.0);
    assert!(!imported.has_effects);
}

#[test]
fn a_neutral_rigcontrol_file_gives_nothing_to_start_from() {
    let text = format!("{RIGCONTROL_HEAD}Preamp: 0 dB\r\nDevice: all\r\n");
    assert!(apo::read_rigcontrol(&text).is_none());
    assert!(!apo::is_active(&text));
    assert!(apo::is_active(&format!("{RIGCONTROL_HEAD}Preamp: 0 dB\r\nConvolution: ambience.wav\r\nDevice: all\r\n")));
}

// ---------------------------------------------------------------- presets

#[test]
fn the_built_in_presets_are_rigcontrol_s_but_one() {
    let names: Vec<String> = presets::built_in().into_iter().map(|p| p.name).collect();
    assert_eq!(
        names,
        ["Flat", "Music", "Rock", "Pop", "Hip-Hop", "Electronic", "Gaming", "Movies", "Voice & Podcast", "Treble Clarity"]
    );
}

#[test]
fn a_preset_brings_its_bands_and_effects_and_switches_the_equaliser_on() {
    let mut s = Sound { mode: EqMode::ThirtyOne, ..Sound::default() };
    let rock = presets::built_in().into_iter().find(|p| p.name == "Rock").unwrap();
    presets::apply(&mut s, &rock);
    assert!(s.eq_on);
    assert_eq!(s.mode, EqMode::Ten);
    let gains: Vec<f32> = s.bands.iter().map(|b| b.db).collect();
    assert_eq!(gains, [4.0, 3.0, 1.0, -1.0, -2.0, 0.0, 2.0, 3.0, 4.0, 3.0]);
    assert_eq!(s.effects, effects(30, 30, 5, 20, 40));
    assert_eq!(s.preset.as_deref(), Some("Rock"));
}

#[test]
fn saving_a_preset_keeps_the_current_settings_under_a_name() {
    let mut s = sound(effects(10, 0, 0, 0, 0), [1.0; 10]);
    presets::save(&mut s, " Mine ").unwrap();
    assert_eq!(s.own_presets.len(), 1);
    assert_eq!(s.own_presets[0].name, "Mine");
    assert_eq!(s.preset.as_deref(), Some("Mine"));
    // Saving again under the same name replaces it.
    s.effects.bass = 20;
    presets::save(&mut s, "mine").unwrap();
    assert_eq!(s.own_presets.len(), 1);
    assert_eq!(s.own_presets[0].effects.bass, 20);
    presets::delete(&mut s, "MINE");
    assert!(s.own_presets.is_empty());
    assert_eq!(s.preset, None);
}

#[test]
fn bad_preset_names_are_refused_with_a_reason() {
    let mut s = Sound::default();
    assert_eq!(presets::save(&mut s, "  "), Err("Type a name for the preset."));
    assert_eq!(presets::save(&mut s, "rock"), Err("That's a built-in preset. Choose another name."));
    assert_eq!(presets::save(&mut s, &"x".repeat(41)), Err("Preset names can be at most 40 characters."));
    assert_eq!(presets::save(&mut s, "a\nb"), Err("Preset names can't contain line breaks."));
    assert!(s.own_presets.is_empty());
}

// ---------------------------------------------------------------- ambience

#[test]
fn the_ambience_impulse_is_a_stereo_float_wav() {
    let wav = ambience::wav(70, 48000);
    assert_eq!(&wav[0..4], b"RIFF");
    assert_eq!(&wav[8..12], b"WAVE");
    assert_eq!(u16::from_le_bytes([wav[20], wav[21]]), 3); // IEEE float
    assert_eq!(u16::from_le_bytes([wav[22], wav[23]]), 2);
    assert_eq!(u32::from_le_bytes([wav[24], wav[25], wav[26], wav[27]]), 48000);
    let frames = (48000.0 * 0.35_f64).round() as usize;
    assert_eq!(wav.len(), 8 + 4 + (8 + 18) + (8 + 4) + (8 + frames * 2 * 4));
    // The first frame is the dry signal, 1 on both sides.
    let data = wav.len() - frames * 8;
    assert_eq!(f32::from_le_bytes(wav[data..data + 4].try_into().unwrap()), 1.0);
    assert_eq!(f32::from_le_bytes(wav[data + 4..data + 8].try_into().unwrap()), 1.0);
}

#[test]
fn the_ambience_impulse_is_the_same_each_time_and_follows_the_level() {
    assert_eq!(ambience::wav(70, 48000), ambience::wav(70, 48000));
    assert_ne!(ambience::wav(70, 48000), ambience::wav(71, 48000));
    assert_ne!(ambience::wav(70, 48000), ambience::wav(70, 44100));
}

#[test]
fn the_ambience_tail_carries_the_wet_energy() {
    let channels = ambience::impulse(100, 48000);
    let energy: f64 = channels[0][1..].iter().map(|v| f64::from(*v) * f64::from(*v)).sum();
    assert!((energy - 0.35 * 0.35).abs() < 1e-4, "{energy}");
    assert_ne!(channels[0], channels[1]);
    let dry = ambience::impulse(0, 48000);
    assert!(dry[0][1..].iter().all(|v| *v == 0.0));
}

// ---------------------------------------------------------------- files

mod files {
    use app_core::sound::files::{apply, write_if_changed, Applied};
    use app_core::sound::{is_virtual_name, Effects, Output, Sound};
    use std::fs;

    const ID: &str = "{0.0.0.00000000}.{9a828b4a-e626-46d3-b084-908d7994216b}";

    fn headphones() -> Output {
        Output { id: ID.into(), name: "Headphones".into(), channels: 2, rate: 48000, virtual_device: false }
    }

    fn on(ambience: u8) -> Sound {
        let mut sound = Sound { eq_on: true, device: Some(ID.into()), ..Sound::default() };
        sound.bands[5].db = 3.0;
        sound.effects = Effects { ambience, ..Effects::default() };
        sound
    }

    #[test]
    fn a_file_is_written_only_when_it_changes() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a.txt");
        assert!(write_if_changed(&path, b"one").unwrap());
        assert!(!write_if_changed(&path, b"one").unwrap());
        assert!(write_if_changed(&path, b"two").unwrap());
        assert_eq!(fs::read(&path).unwrap(), b"two");
        let left: Vec<_> = fs::read_dir(dir.path()).unwrap().map(|e| e.unwrap().file_name()).collect();
        assert_eq!(left.len(), 1, "{left:?}");
    }

    #[test]
    fn switched_on_it_writes_its_file_and_the_include() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("config.txt"), "Preamp: 0 dB\r\nInclude: AudioController.txt\r\n").unwrap();
        let applied = apply(dir.path(), &on(0), Some(&headphones()), true).unwrap();
        assert_eq!(applied, Applied::Equalised);
        let ours = fs::read_to_string(dir.path().join("iMusela.txt")).unwrap();
        assert!(ours.contains("Device: {9a828b4a-e626-46d3-b084-908d7994216b}\r\n"));
        assert!(ours.contains("Filter 1: ON PK Fc 1000 Hz Gain 3 dB Q 1\r\n"));
        assert_eq!(
            fs::read_to_string(dir.path().join("config.txt")).unwrap(),
            "Preamp: 0 dB\r\nInclude: AudioController.txt\r\nInclude: iMusela.txt\r\n"
        );
        assert!(!dir.path().join("iMusela-ambience.wav").exists());
    }

    #[test]
    fn ambience_writes_its_impulse_at_the_device_s_rate() {
        let dir = tempfile::tempdir().unwrap();
        let mut output = headphones();
        output.rate = 44100;
        apply(dir.path(), &on(40), Some(&output), true).unwrap();
        let wav = fs::read(dir.path().join("iMusela-ambience.wav")).unwrap();
        assert_eq!(wav, app_core::sound::ambience::wav(40, 44100));
        assert!(fs::read_to_string(dir.path().join("iMusela.txt")).unwrap().contains("Convolution: iMusela-ambience.wav"));
    }

    #[test]
    fn off_and_never_written_touches_nothing() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("config.txt"), "Preamp: 0 dB\r\n").unwrap();
        let applied = apply(dir.path(), &Sound::default(), Some(&headphones()), true).unwrap();
        assert_eq!(applied, Applied::Nothing);
        assert!(!dir.path().join("iMusela.txt").exists());
        assert_eq!(fs::read_to_string(dir.path().join("config.txt")).unwrap(), "Preamp: 0 dB\r\n");
    }

    #[test]
    fn off_after_being_on_leaves_the_file_neutral() {
        let dir = tempfile::tempdir().unwrap();
        apply(dir.path(), &on(0), Some(&headphones()), true).unwrap();
        let mut off = on(0);
        off.eq_on = false;
        assert_eq!(apply(dir.path(), &off, Some(&headphones()), true).unwrap(), Applied::Neutral);
        let ours = fs::read_to_string(dir.path().join("iMusela.txt")).unwrap();
        assert!(!ours.contains("Filter"), "{ours}");
    }

    #[test]
    fn a_device_without_equalizer_apo_or_gone_leaves_it_neutral() {
        let dir = tempfile::tempdir().unwrap();
        apply(dir.path(), &on(0), Some(&headphones()), true).unwrap();
        assert_eq!(apply(dir.path(), &on(0), Some(&headphones()), false).unwrap(), Applied::Neutral);
        assert_eq!(apply(dir.path(), &on(0), None, true).unwrap(), Applied::Neutral);
        assert!(!fs::read_to_string(dir.path().join("iMusela.txt")).unwrap().contains("Filter"));
    }

    #[test]
    fn virtual_devices_are_known_by_name() {
        for name in ["CABLE Input (VB-Audio Virtual Cable)", "CABLE In 16ch (VB-Audio Virtual Cable)", "Voicemod Virtual Audio Device", "VoiceMeeter Input", "Speakers (Steam Streaming Speakers)"] {
            assert!(is_virtual_name(name), "{name}");
        }
        for name in ["Headphones (Crusher ANC 2)", "Speakers (Realtek(R) Audio)", "LG TV (NVIDIA High Definition Audio)"] {
            assert!(!is_virtual_name(name), "{name}");
        }
    }
}

#[cfg(windows)]
#[test]
fn listing_outputs_reads_without_changing_anything() {
    let outputs = app_core::sound::windows::outputs();
    for output in &outputs {
        assert!(apo::device_selector(&output.id).is_some(), "{}", output.id);
        assert!(output.channels > 0 && output.rate > 0);
    }
    if let Some(default) = app_core::sound::windows::default_output() {
        assert!(outputs.iter().any(|output| output.id == default));
    }
    let _ = app_core::sound::windows::find_apo();
}

// ---------------------------------------------------------------- changes

mod changes {
    use app_core::sound::{apo, change, import, EqMode, Sound, SoundChange};

    fn from_json(json: &str) -> SoundChange {
        serde_json::from_str(json).unwrap()
    }

    #[test]
    fn the_page_s_changes_are_read_from_json() {
        assert!(matches!(from_json(r#"{"kind":"eq-on","on":true}"#), SoundChange::EqOn { on: true }));
        assert!(matches!(from_json(r#"{"kind":"band","index":2,"db":1.5}"#), SoundChange::Band { index: 2, hz: None, .. }));
        assert!(matches!(from_json(r#"{"kind":"mode","mode":"thirty-one"}"#), SoundChange::Mode { mode: EqMode::ThirtyOne }));
    }

    #[test]
    fn a_band_moves_within_its_limits_and_the_preset_no_longer_holds() {
        let mut s = Sound { preset: Some("Rock".into()), ..Sound::default() };
        change(&mut s, SoundChange::Band { index: 1, hz: Some(10.0), db: 40.0 }).unwrap();
        assert_eq!(s.bands[1].hz, 33.0);
        assert_eq!(s.bands[1].db, 24.0);
        assert_eq!(s.preset, None);
        assert_eq!(change(&mut s, SoundChange::Band { index: 10, hz: None, db: 0.0 }), Err("No such band."));
    }

    #[test]
    fn a_third_octave_band_and_an_effect_change() {
        let mut s = Sound::default();
        change(&mut s, SoundChange::ThirdOctave { index: 30, db: -30.0 }).unwrap();
        assert_eq!(s.third_octave[30], -24.0);
        change(&mut s, SoundChange::Effect { name: "surround".into(), level: 140 }).unwrap();
        assert_eq!(s.effects.surround, 100);
        assert_eq!(change(&mut s, SoundChange::Effect { name: "echo".into(), level: 1 }), Err("No such effect."));
    }

    #[test]
    fn presets_load_save_and_delete_by_change() {
        let mut s = Sound::default();
        change(&mut s, SoundChange::Preset { name: "pop".into() }).unwrap();
        assert_eq!(s.preset.as_deref(), Some("Pop"));
        assert!(s.eq_on);
        assert_eq!(change(&mut s, SoundChange::Preset { name: "nope".into() }), Err("No such preset."));
        change(&mut s, SoundChange::SavePreset { name: "Mine".into() }).unwrap();
        change(&mut s, SoundChange::DeletePreset { name: "Mine".into() }).unwrap();
        assert!(s.own_presets.is_empty());
    }

    #[test]
    fn the_switch_the_mode_and_the_device() {
        let mut s = Sound::default();
        change(&mut s, SoundChange::EqOn { on: true }).unwrap();
        change(&mut s, SoundChange::Mode { mode: EqMode::ThirtyOne }).unwrap();
        change(&mut s, SoundChange::Device { id: "{0.0.0.00000000}.{AB}".into() }).unwrap();
        assert!(s.eq_on);
        assert_eq!(s.mode, EqMode::ThirtyOne);
        assert_eq!(s.device.as_deref(), Some("{0.0.0.00000000}.{ab}"));
    }

    #[test]
    fn importing_rigcontrol_s_equaliser_switches_it_on() {
        let text = "Filter 1: ON PK Fc 64 Hz Gain 5 dB Q 1\r\n";
        let mut s = Sound { preset: Some("Rock".into()), ..Sound::default() };
        import(&mut s, &apo::read_rigcontrol(text).unwrap());
        assert!(s.eq_on);
        assert_eq!(s.mode, EqMode::Ten);
        assert_eq!(s.bands[1].db, 5.0);
        assert_eq!(s.preset, None);
    }
}
