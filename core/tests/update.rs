use app_core::update::{installer_version, newest, stale, Version};

const PRODUCT: &str = "App Name";

fn v(text: &str) -> Version {
    Version::parse(text).unwrap()
}

#[test]
fn versions_compare_by_number_not_by_text() {
    assert!(v("0.12.0") > v("0.9.0"));
    assert!(v("1.0.0") > v("0.99.99"));
    assert!(v("0.12.1") > v("0.12.0"));
    assert_eq!(v("0.12.0"), v("0.12.0"));
    assert_eq!(Version::parse("0.12"), None);
    assert_eq!(Version::parse("0.12.x"), None);
    assert_eq!(v("0.12.0").to_string(), "0.12.0");
}

#[test]
fn an_installer_is_known_by_its_name() {
    assert_eq!(installer_version("App Name_0.13.0_x64-setup.exe", PRODUCT), Some(v("0.13.0")));
    assert_eq!(installer_version("app name_0.13.0_x64-setup.EXE", PRODUCT), Some(v("0.13.0")));
    // Another program's installer, a half-copied file, or something else.
    assert_eq!(installer_version("Other_0.13.0_x64-setup.exe", PRODUCT), None);
    assert_eq!(installer_version("App Name Install Test_0.13.0_x64-setup.exe", PRODUCT), None);
    assert_eq!(installer_version("App Name_0.13.0_x64-setup.exe.part", PRODUCT), None);
    assert_eq!(installer_version("notes.txt", PRODUCT), None);
}

#[test]
fn the_newest_installer_above_this_version_is_picked() {
    let files = ["App Name_0.12.0_x64-setup.exe", "App Name_0.14.0_x64-setup.exe", "App Name_0.13.2_x64-setup.exe", "readme.txt"];
    assert_eq!(newest(files, PRODUCT, &v("0.12.0")), Some((v("0.14.0"), "App Name_0.14.0_x64-setup.exe".to_string())));
}

#[test]
fn nothing_newer_means_no_update() {
    let files = ["App Name_0.12.0_x64-setup.exe", "App Name_0.11.0_x64-setup.exe"];
    assert_eq!(newest(files, PRODUCT, &v("0.12.0")), None);
    assert_eq!(newest(Vec::<&str>::new(), PRODUCT, &v("0.12.0")), None);
}

#[test]
fn installers_not_newer_than_this_version_are_cleared_away() {
    let files = ["App Name_0.11.0_x64-setup.exe", "App Name_0.12.0_x64-setup.exe", "App Name_0.13.0_x64-setup.exe", "readme.txt"];
    assert_eq!(stale(files, PRODUCT, &v("0.12.0")), vec!["App Name_0.11.0_x64-setup.exe".to_string(), "App Name_0.12.0_x64-setup.exe".to_string()]);
}
