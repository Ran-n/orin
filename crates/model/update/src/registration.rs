// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/15 00:22:23.507360
//+ Revised: 	2026/11/25 19:50:56.653527
// -----------------------------------------------------------------------------

//! Keeping Windows' record of an installed Orin in step with the binary that is there.
//!
//! The installer writes the version into the uninstall registration, which is what Settings ›
//! Apps shows. An in-app update only swaps the binary, so the registration is brought up to date
//! at the next start, by the new version itself. A portable copy somewhere else is not the
//! installed one and never touches the registration.

use std::{io, path::Path};

/// The installer's identity: `AppId` in `packaging/windows/orin.iss`. The installer test builds
/// Orin and its installer with `ORIN_INSTALLER_APP_ID` set to one of its own, so that it can run
/// beside a real installation; such a build is never released.
pub const APP_ID: &str = match option_env!("ORIN_INSTALLER_APP_ID") {
    Some(id) => id,
    None => "A79D4647-CB82-4B48-90B2-18D32F8A43C5",
};

/// The registration the installer with identity `app_id` creates under `HKEY_CURRENT_USER`;
/// Inno Setup appends the `_is1`.
pub fn uninstall_key(app_id: &str) -> String {
    format!("Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\{{{app_id}}}_is1")
}

/// The registration to keep in step. Debug builds honour `ORIN_UPDATE_REGISTRATION`, so tests
/// never touch a real installation's.
pub fn key() -> String {
    if cfg!(debug_assertions)
        && let Ok(key) = std::env::var("ORIN_UPDATE_REGISTRATION")
    {
        return key;
    }
    uninstall_key(APP_ID)
}

/// The name to show for `registered`. Installers up to 0.3.0 registered "Orin version X", which
/// would go stale the same way the version did; later ones register the bare name.
pub fn display_name(registered: &str) -> &str {
    registered
        .rsplit_once(" version ")
        .map_or(registered, |(name, _)| name)
}

/// The value Inno Setup stores the installation folder in.
pub const APP_PATH: &str = "Inno Setup: App Path";

/// The values that say which Orin is installed, as Settings › Apps shows it.
pub const DISPLAY_NAME: &str = "DisplayName";
pub const DISPLAY_VERSION: &str = "DisplayVersion";
/// Inno Setup writes each number under both names; Windows reads either.
#[cfg(windows)]
const MAJOR_VERSION: [&str; 2] = ["MajorVersion", "VersionMajor"];
#[cfg(windows)]
const MINOR_VERSION: [&str; 2] = ["MinorVersion", "VersionMinor"];

/// What [`sync`] found.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Registration {
    /// No installation is registered, or it is of another copy than `executable`.
    NotInstalled,
    /// The registration already showed this version.
    Current,
    /// The registration showed another version and now shows this one.
    Updated,
}

/// Whether `registered`, the folder an installation is registered in, is where `executable` is.
/// Windows paths ignore case, and the installer may or may not leave a trailing separator.
pub fn same_folder(registered: &str, executable: &Path) -> bool {
    let normal = |path: &str| {
        path.trim_end_matches(['\\', '/'])
            .replace('/', "\\")
            .to_lowercase()
    };
    executable
        .parent()
        .is_some_and(|folder| normal(registered) == normal(&folder.to_string_lossy()))
}

/// Make the registration under `key` show `version`, when it is `executable` that is installed.
#[cfg(windows)]
pub fn sync(key: &str, executable: &Path, version: &semver::Version) -> io::Result<Registration> {
    let Some(key) = registry::Key::open(key)? else {
        return Ok(Registration::NotInstalled);
    };
    let installed = key
        .text(APP_PATH)?
        .is_some_and(|folder| same_folder(&folder, executable));
    if !installed {
        return Ok(Registration::NotInstalled);
    }
    let shown = version.to_string();
    let registered = key.text(DISPLAY_NAME)?.unwrap_or_default();
    let name = display_name(&registered);
    if key.text(DISPLAY_VERSION)?.as_deref() == Some(shown.as_str()) && name == registered {
        return Ok(Registration::Current);
    }
    key.set_text(DISPLAY_NAME, name)?;
    write_version(&key, version)?;
    Ok(Registration::Updated)
}

/// Write `version` under every name Windows reads it from.
#[cfg(windows)]
fn write_version(key: &registry::Key, version: &semver::Version) -> io::Result<()> {
    for (names, number) in [
        (MAJOR_VERSION, version.major),
        (MINOR_VERSION, version.minor),
    ] {
        let number = u32::try_from(number).map_err(io::Error::other)?;
        for name in names {
            key.set_number(name, number)?;
        }
    }
    // Last, so a failure part-way leaves a version that is retried at the next start.
    key.set_text(DISPLAY_VERSION, &version.to_string())
}

/// Only Windows keeps a registration: the Linux installer records no version, and
/// [`crate::bundle`] keeps the macOS one.
#[cfg(not(windows))]
pub fn sync(
    _key: &str,
    _executable: &Path,
    _version: &semver::Version,
) -> io::Result<Registration> {
    Ok(Registration::NotInstalled)
}

#[cfg(windows)]
mod registry;
#[cfg(test)]
mod tests;
