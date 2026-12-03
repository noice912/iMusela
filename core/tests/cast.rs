use app_core::cast::{cast_parent, find_tv, monitor_device_id, CastState, Output, Tv};

#[test]
fn a_monitor_path_gives_its_device_id() {
    let path = r"\\?\DISPLAY#SAM0A7D#3&259d354&0&UID256#{e6f07b5f-ee97-4a90-b076-33f57bf4eaa7}";
    assert_eq!(monitor_device_id(path).as_deref(), Some(r"DISPLAY\SAM0A7D\3&259d354&0&UID256"));
    assert_eq!(monitor_device_id(r"\\?\DISPLAY#GSM5B55#5&13d91af0&0&UID4352").as_deref(), Some(r"DISPLAY\GSM5B55\5&13d91af0&0&UID4352"));
    assert_eq!(monitor_device_id(""), None);
    assert_eq!(monitor_device_id(r"\\?\nothing"), None);
}

#[test]
fn a_monitor_hanging_off_wifi_direct_is_cast_to() {
    // A TV cast to that the graphics driver calls HDMI.
    assert!(cast_parent(r"SWD\WiFiDirect\1E:AF:4A:FF:99:DC#Miracast"));
    assert!(cast_parent(r"swd\wifidirect\1e:af:4a:ff:99:dc"));
    assert!(!cast_parent(r"PCI\VEN_10DE&DEV_2782&SUBSYS_40CA1458&REV_A1\4&256a0aa8&0&0008"));
    assert!(!cast_parent(""));
}

fn output(source: &str, wireless: bool, name: &str) -> Output {
    Output { source: source.into(), wireless, name: name.into() }
}

#[test]
fn no_wireless_display_is_no_tv() {
    let outputs = [output(r"\\.\DISPLAY1", false, "Dell"), output(r"\\.\DISPLAY2", false, "LG")];
    assert_eq!(find_tv(&outputs), Tv::None);
    assert_eq!(find_tv(&[]), Tv::None);
}

#[test]
fn a_tv_with_a_screen_of_its_own_is_found_by_its_display_id() {
    let outputs = [output(r"\\.\DISPLAY1", false, "Dell"), output(r"\\.\DISPLAY3", true, "Living Room TV")];
    assert_eq!(find_tv(&outputs), Tv::Own { id: r"\\.\DISPLAY3".into(), name: "Living Room TV".into() });
}

#[test]
fn a_tv_copying_another_screen_is_not_yet_its_own() {
    let outputs = [output(r"\\.\DISPLAY1", false, "Dell"), output(r"\\.\DISPLAY1", true, "Living Room TV")];
    assert_eq!(find_tv(&outputs), Tv::Copying { name: "Living Room TV".into() });
}

#[test]
fn a_tv_with_no_name_is_called_tv() {
    let outputs = [output(r"\\.\DISPLAY4", true, "  ")];
    assert_eq!(find_tv(&outputs), Tv::Own { id: r"\\.\DISPLAY4".into(), name: "TV".into() });
}

#[test]
fn the_state_reads_plainly_for_the_page() {
    assert_eq!(serde_json::to_string(&CastState::Off).unwrap(), r#"{"state":"off"}"#);
    assert_eq!(serde_json::to_string(&CastState::Looking).unwrap(), r#"{"state":"looking"}"#);
    assert_eq!(serde_json::to_string(&CastState::On { tv: "TV".into() }).unwrap(), r#"{"state":"on","tv":"TV"}"#);
}
