use app_core::settings::{load, save, CalmMode, Settings};

#[test]
fn missing_file_gives_defaults() {
    let dir = tempfile::tempdir().unwrap();
    let s = load(&dir.path().join("settings.json"));
    assert!(s.light_on);
    assert!(s.displays_off.is_empty());
    assert_eq!(s.followed_source, None);
}

#[test]
fn save_then_load_round_trips() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("nested").join("settings.json");
    let s = Settings {
        light_on: false,
        displays_off: vec!["DISPLAY1".into()],
        followed_source: Some("spotify".into()),
        calm: CalmMode::Always,
        hide_for_fullscreen: false,
        icon_on: false,
        lyrics_on: false,
        lyrics_display: Some("DISPLAY2".into()),
        player_on: false,
        companion_on: true,
        wallpaper_on: true,
        welcomed: true,
        stage_on: false,
        stage_here: true,
        stage_window: false,
        stage_window_place: Some(app_core::settings::WindowPlace { x: -8, y: 40, width: 1280, height: 720 }),
        lyrics_deeper: false,
        tv_link: true,
        tv_link_code: Some("004211".into()),
        tv_link_sessions: vec!["00112233445566778899aabbccddeeff".into()],
        safe_mode: true,
        lyrics_size: app_core::settings::LyricsSize::Large,
        lyrics_side: app_core::settings::LyricsSide::Middle,
        lyrics_lines: app_core::settings::LyricsLines::One,
        calm_before: CalmMode::Never,
        lyrics_hide_paused: true,
        lyrics_sync: false,
        light_sparks: true,
        sound: app_core::sound::Sound {
            device: Some("{0.0.0.00000000}.{ab}".into()),
            eq_on: true,
            mode: app_core::sound::EqMode::ThirtyOne,
            effects: app_core::sound::Effects { bass: 40, ambience: 20, ..Default::default() },
            preset: Some("Rock".into()),
            ..Default::default()
        },
    };
    save(&path, &s).unwrap();
    assert_eq!(load(&path), s);
}

#[test]
fn corrupt_file_gives_defaults_and_is_kept_as_bad() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.json");
    let bad = dir.path().join("settings.bad.json");
    std::fs::write(&bad, "older bad").unwrap();
    std::fs::write(&path, "{ not json").unwrap();
    assert_eq!(load(&path), Settings::default());
    assert!(!path.exists());
    assert_eq!(std::fs::read_to_string(&bad).unwrap(), "{ not json");
}

#[test]
fn save_replaces_an_existing_file_and_leaves_no_temp_files() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.json");
    save(&path, &Settings::default()).unwrap();
    let second = Settings {
        light_on: false,
        displays_off: vec!["D2".into()],
        followed_source: Some("chrome".into()),
        ..Settings::default()
    };
    save(&path, &second).unwrap();
    assert_eq!(load(&path), second);
    let names: Vec<_> = std::fs::read_dir(dir.path())
        .unwrap()
        .map(|e| e.unwrap().file_name())
        .collect();
    assert_eq!(names, vec![std::ffi::OsString::from("settings.json")]);
}

#[test]
fn missing_file_gives_the_phase_2_defaults() {
    let dir = tempfile::tempdir().unwrap();
    let s = load(&dir.path().join("settings.json"));
    assert_eq!(s.calm, CalmMode::Auto);
    assert!(s.hide_for_fullscreen);
    assert!(s.icon_on);
}

#[test]
fn a_file_written_before_phase_2_loads_with_the_new_defaults() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.json");
    std::fs::write(
        &path,
        r#"{ "light_on": false, "displays_off": ["DISPLAY2"], "followed_source": "Spotify.exe" }"#,
    )
    .unwrap();
    let s = load(&path);
    assert!(!s.light_on);
    assert_eq!(s.displays_off, vec!["DISPLAY2".to_string()]);
    assert_eq!(s.followed_source.as_deref(), Some("Spotify.exe"));
    assert_eq!(s.calm, CalmMode::Auto);
    assert!(s.hide_for_fullscreen);
    assert!(s.icon_on);
    assert!(!dir.path().join("settings.bad.json").exists());
}

#[test]
fn calm_is_saved_as_a_plain_word() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.json");
    save(&path, &Settings { calm: CalmMode::Always, ..Settings::default() }).unwrap();
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(text.contains(r#""calm": "always""#), "{text}");
}

#[test]
fn missing_file_gives_lyrics_on_and_no_chosen_screen() {
    let dir = tempfile::tempdir().unwrap();
    let s = load(&dir.path().join("settings.json"));
    assert!(s.lyrics_on);
    assert_eq!(s.lyrics_display, None);
}

#[test]
fn a_file_written_before_phase_3_loads_with_lyrics_on() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.json");
    std::fs::write(
        &path,
        r#"{ "light_on": true, "displays_off": [], "followed_source": null,
             "calm": "never", "hide_for_fullscreen": false, "icon_on": false }"#,
    )
    .unwrap();
    let s = load(&path);
    assert_eq!(s.calm, CalmMode::Never);
    assert!(!s.icon_on);
    assert!(s.lyrics_on);
    assert_eq!(s.lyrics_display, None);
    assert!(!dir.path().join("settings.bad.json").exists());
}

#[test]
fn the_lyrics_choices_round_trip() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.json");
    let s = Settings {
        lyrics_on: false,
        lyrics_display: Some("DISPLAY2".into()),
        ..Settings::default()
    };
    save(&path, &s).unwrap();
    assert_eq!(load(&path), s);
}

#[test]
fn the_player_is_on_unless_switched_off() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.json");
    assert!(load(&path).player_on);
    std::fs::write(&path, r#"{ "lyrics_on": false }"#).unwrap();
    assert!(load(&path).player_on);
    let off = Settings { player_on: false, ..Settings::default() };
    save(&path, &off).unwrap();
    assert_eq!(load(&path), off);
}

#[test]
fn listening_for_the_browser_is_off_until_asked_for_and_is_remembered() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.json");
    assert!(!load(&path).companion_on);
    std::fs::write(&path, r#"{"light_on":true}"#).unwrap();
    assert!(!load(&path).companion_on);
    let on = Settings { companion_on: true, ..Settings::default() };
    save(&path, &on).unwrap();
    assert!(load(&path).companion_on);
}

#[test]
fn the_welcome_is_shown_once_and_that_is_remembered() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.json");
    assert!(!load(&path).welcomed);
    // Settings saved by an older version have never shown it.
    std::fs::write(&path, r#"{"light_on":true}"#).unwrap();
    assert!(!load(&path).welcomed);
    let seen = Settings { welcomed: true, ..Settings::default() };
    save(&path, &seen).unwrap();
    assert!(load(&path).welcomed);
}

#[test]
fn the_big_screen_is_on_for_a_second_monitor_but_not_over_the_only_one() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.json");
    let fresh = load(&path);
    assert!(fresh.stage_on);
    assert!(!fresh.stage_here);
}

#[test]
fn over_the_only_monitor_the_big_screen_is_a_window_unless_switched_off() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.json");
    let fresh = load(&path);
    assert!(fresh.stage_window);
    assert_eq!(fresh.stage_window_place, None);
    // Settings saved before there was a window keep it on.
    std::fs::write(&path, r#"{ "stage_here": false }"#).unwrap();
    assert!(load(&path).stage_window);
}

#[test]
fn the_deeper_lyrics_search_is_on_unless_switched_off() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.json");
    assert!(load(&path).lyrics_deeper);
    std::fs::write(&path, r#"{ "lyrics_deeper": false }"#).unwrap();
    assert!(!load(&path).lyrics_deeper);
}

#[test]
fn lyrics_are_kept_in_step_unless_switched_off() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.json");
    assert!(load(&path).lyrics_sync);
    std::fs::write(&path, r#"{ "lyrics_sync": false }"#).unwrap();
    assert!(!load(&path).lyrics_sync);
}

#[test]
fn the_light_is_a_smooth_glow_until_sparks_are_chosen() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.json");
    assert!(!load(&path).light_sparks);
    std::fs::write(&path, r#"{ "light_sparks": true }"#).unwrap();
    assert!(load(&path).light_sparks);
}

#[test]
fn the_tv_link_starts_off_with_no_code() {
    let settings = Settings::default();
    assert!(!settings.tv_link);
    assert_eq!(settings.tv_link_code, None);
}

#[test]
fn the_lyrics_size_is_medium_unless_chosen_and_reads_from_its_name() {
    use app_core::settings::LyricsSize;
    assert_eq!(Settings::default().lyrics_size, LyricsSize::Medium);
    let small: Settings = serde_json::from_str(r#"{"lyrics_size":"small"}"#).unwrap();
    assert_eq!(small.lyrics_size, LyricsSize::Small);
    assert!(LyricsSize::Small.scale() < LyricsSize::Medium.scale());
    assert!(LyricsSize::Large.scale() > LyricsSize::Medium.scale());
    assert!(LyricsSize::ExtraLarge.scale() > LyricsSize::Large.scale());
    // Kept in the settings file by its own name.
    let extra: Settings = serde_json::from_str(r#"{"lyrics_size":"extra-large"}"#).unwrap();
    assert_eq!(extra.lyrics_size, LyricsSize::ExtraLarge);
}

#[test]
fn the_lyrics_show_three_lines_unless_chosen() {
    use app_core::settings::LyricsLines;
    assert_eq!(Settings::default().lyrics_lines, LyricsLines::Three);
    // Paused, they dim unless chosen to go.
    assert!(!Settings::default().lyrics_hide_paused);
    let one: Settings = serde_json::from_str(r#"{"lyrics_lines":"one"}"#).unwrap();
    assert_eq!(one.lyrics_lines, LyricsLines::One);
    assert_eq!(LyricsLines::One.count(), 1);
    assert_eq!(LyricsLines::Two.count(), 2);
    assert_eq!(LyricsLines::Three.count(), 3);
}

#[test]
fn the_moon_goes_back_to_the_calm_chosen_before() {
    let mut settings = Settings { calm: CalmMode::Never, ..Settings::default() };
    settings.switch_calm(true);
    assert_eq!(settings.calm, CalmMode::Always);
    settings.switch_calm(false);
    assert_eq!(settings.calm, CalmMode::Never);
    // Off when it is not on changes nothing; Always chosen in the tray goes back to the default.
    settings.switch_calm(false);
    assert_eq!(settings.calm, CalmMode::Never);
    let mut always = Settings { calm: CalmMode::Always, ..Settings::default() };
    always.switch_calm(true);
    always.switch_calm(false);
    assert_eq!(always.calm, CalmMode::Auto);
}

#[test]
fn a_reset_goes_back_to_how_it_was_at_install_but_keeps_safe_mode_and_the_welcome() {
    let changed = Settings {
        light_on: false,
        followed_source: Some("Spotify.exe".into()),
        calm: CalmMode::Always,
        player_on: false,
        tv_link: true,
        tv_link_code: Some("1234".into()),
        tv_link_sessions: vec!["session".into()],
        welcomed: true,
        safe_mode: true,
        ..Settings::default()
    };
    let reset = changed.reset();
    assert_eq!(reset, Settings { welcomed: true, safe_mode: true, ..Settings::default() });
    // Off stays off.
    let plain = Settings { welcomed: true, ..Settings::default() };
    assert!(!plain.reset().safe_mode);
}


#[test]
fn the_sound_sheet_is_off_until_switched_on_and_is_brought_into_range_on_load() {
    assert!(!Settings::default().sound.eq_on);
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.json");
    std::fs::write(
        &path,
        r#"{"sound":{"eq_on":true,"effects":{"bass":250},"third_octave":[99],"bands":[{"hz":5,"db":-80}]}}"#,
    )
    .unwrap();
    let sound = load(&path).sound;
    assert!(sound.eq_on);
    assert_eq!(sound.effects.bass, 100);
    assert_eq!(sound.third_octave.len(), 31);
    assert_eq!(sound.third_octave[0], 24.0);
    assert_eq!(sound.bands.len(), 10);
    assert_eq!(sound.bands[0].db, -24.0);
}

#[test]
fn a_reset_switches_the_equaliser_off_but_keeps_the_user_s_presets() {
    let mut changed = Settings::default();
    changed.sound.eq_on = true;
    app_core::sound::presets::save(&mut changed.sound, "Mine").unwrap();
    let reset = changed.reset();
    assert!(!reset.sound.eq_on);
    assert_eq!(reset.sound.own_presets.len(), 1);
    assert_eq!(reset.sound.preset, None);
}
