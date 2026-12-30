//! Starting with Windows: the entry that does it, and whether it is ours.

use std::path::Path;

#[cfg(windows)]
pub mod windows;
/// Read and switch starting with the system; a Mac build adds `macos.rs` with the same names.
#[cfg(windows)]
pub use windows::{enabled, set};
#[cfg(target_os = "macos")]
pub mod macos;
#[cfg(target_os = "macos")]
pub use macos::{enabled, set};

/// The entry's name in the user's list of programs that start with Windows.
pub const RUN_NAME: &str = "iMusela";

/// What the entry runs: the program, in quotes, since its path has spaces.
pub fn run_command(exe: &Path) -> String {
    format!("\"{}\"", exe.display())
}

/// Whether an entry starts this very program.
pub fn is_ours(value: &str, exe: &Path) -> bool {
    let value = value.trim().trim_matches('"');
    !value.is_empty() && value.eq_ignore_ascii_case(&exe.display().to_string())
}
