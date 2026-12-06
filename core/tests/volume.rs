use app_core::audio::volume::{level, together, AppVolume};

#[test]
fn a_volume_asked_for_is_kept_between_nothing_and_full() {
    assert_eq!(level(0.42), Some(0.42));
    assert_eq!(level(-3.0), Some(0.0));
    assert_eq!(level(7.0), Some(1.0));
    assert_eq!(level(f64::NAN), None);
    assert_eq!(level(f64::INFINITY), None);
}

#[test]
fn an_apps_sounds_together_are_as_loud_as_the_loudest_and_muted_only_if_all_are() {
    let quiet = AppVolume { level: 0.2, muted: false };
    let loud = AppVolume { level: 0.8, muted: true };
    assert_eq!(together(&[quiet, loud]), Some(AppVolume { level: 0.8, muted: false }));
    assert_eq!(together(&[loud]), Some(loud));
    assert_eq!(together(&[]), None);
}
