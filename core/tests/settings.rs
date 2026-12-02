use app_core::settings::{load, save, Settings};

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
    };
    save(&path, &second).unwrap();
    assert_eq!(load(&path), second);
    let names: Vec<_> = std::fs::read_dir(dir.path())
        .unwrap()
        .map(|e| e.unwrap().file_name())
        .collect();
    assert_eq!(names, vec![std::ffi::OsString::from("settings.json")]);
}
