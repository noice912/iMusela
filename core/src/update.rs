//! Updating from a folder on this computer: each new build's installer is put
//! there, and the app installs the newest one above its own version. Pure
//! logic: which file is newest, and which are left over.

use std::fmt;

/// A version such as 0.12.0, compared number by number.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Version(pub u64, pub u64, pub u64);

impl Version {
    /// Exactly three numbers with dots between them; anything else is None.
    pub fn parse(text: &str) -> Option<Version> {
        let mut parts = text.split('.').map(|part| part.parse::<u64>().ok());
        let version = Version(parts.next()??, parts.next()??, parts.next()??);
        parts.next().is_none().then_some(version)
    }
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.0, self.1, self.2)
    }
}

/// The version of this program's installer named `file`, as the build names
/// it ("App Name_0.13.0_x64-setup.exe"); None for any other file.
pub fn installer_version(file: &str, product: &str) -> Option<Version> {
    let lower = file.to_lowercase();
    let rest = lower.strip_prefix(&format!("{}_", product.to_lowercase()))?;
    let version = rest.strip_suffix("_x64-setup.exe")?;
    Version::parse(version)
}

/// The newest installer among `files` that is newer than `current`, with its name.
pub fn newest<'a>(files: impl IntoIterator<Item = &'a str>, product: &str, current: &Version) -> Option<(Version, String)> {
    files
        .into_iter()
        .filter_map(|file| installer_version(file, product).map(|version| (version, file.to_string())))
        .filter(|(version, _)| version > current)
        .max_by_key(|(version, _)| *version)
}

/// The installers among `files` that are not newer than `current`: done with.
pub fn stale<'a>(files: impl IntoIterator<Item = &'a str>, product: &str, current: &Version) -> Vec<String> {
    files
        .into_iter()
        .filter(|file| installer_version(file, product).is_some_and(|version| version <= *current))
        .map(str::to_string)
        .collect()
}
