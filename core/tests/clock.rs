use app_core::clock::is_24_hour;

#[test]
fn windows_formats_with_a_capital_h_count_to_24() {
    assert!(is_24_hour("HH:mm"));
    assert!(is_24_hour("H:mm"));
    assert!(is_24_hour("H.mm 'Uhr'"));
}

#[test]
fn formats_with_a_small_h_count_to_12() {
    assert!(!is_24_hour("h:mm tt"));
    assert!(!is_24_hour("hh:mm tt"));
    assert!(!is_24_hour("tt h:mm"));
}

#[test]
fn quoted_text_and_odd_formats_do_not_count() {
    assert!(!is_24_hour("'H' h:mm"));
    assert!(!is_24_hour(""));
    assert!(!is_24_hour("mm"));
}
