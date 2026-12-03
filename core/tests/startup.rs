use std::path::Path;

use app_core::startup::{is_ours, run_command, RUN_NAME};

#[test]
fn the_command_is_the_program_in_quotes() {
    let exe = Path::new(r"C:\Users\someone\AppData\Local\App Name\app-name.exe");
    assert_eq!(run_command(exe), r#""C:\Users\someone\AppData\Local\App Name\app-name.exe""#);
    assert_eq!(RUN_NAME, "App Name");
}

#[test]
fn a_start_entry_is_ours_only_when_it_starts_this_program() {
    let exe = Path::new(r"C:\Users\someone\AppData\Local\App Name\app-name.exe");
    assert!(is_ours(r#""C:\Users\someone\AppData\Local\App Name\app-name.exe""#, exe));
    // Windows paths do not care about case, and old entries may lack quotes.
    assert!(is_ours(r"c:\users\someone\appdata\local\app name\APP-NAME.EXE", exe));
    assert!(!is_ours(r#""C:\Somewhere\else\app-name.exe""#, exe));
    assert!(!is_ours("", exe));
}

/// Writes to the user's real start-up list, so it only runs when asked
/// (`cargo test -- --ignored`), and only when no entry of that name exists.
#[cfg(windows)]
#[test]
#[ignore]
fn switching_on_and_off_writes_and_removes_the_entry() {
    use app_core::startup::windows::{enabled, set};
    let exe = Path::new(r"C:\Nowhere\App Name test\app-name.exe");
    let other = Path::new(r"C:\Nowhere\else\app-name.exe");
    assert!(!enabled(exe), "an entry already exists; not touching it");
    set(exe, true).unwrap();
    let on = enabled(exe);
    let not_other = !enabled(other);
    set(exe, false).unwrap();
    assert!(on);
    assert!(not_other);
    assert!(!enabled(exe));
    // Switching off twice is fine.
    set(exe, false).unwrap();
}
