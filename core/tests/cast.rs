use app_core::cast::{find_tv, CastState, Output, Tv};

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
