// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 17:55:04.939505
//+ Revised: 	2026/11/25 19:50:56.543011
// -----------------------------------------------------------------------------

//! Keeping a macOS `Orin.app`'s `Info.plist` in step with the binary inside it.
//!
//! The installer's disk image writes the version into the bundle's `Info.plist`, which is what
//! Finder's Get Info shows. An in-app update only swaps `Contents/MacOS/orin`, so the new version
//! corrects the plist at its next start. A binary outside an `.app` bundle has no plist to keep.

use crate::registration::Registration;
use std::{
    fs::{self, File},
    io::{self, Write},
    path::{Path, PathBuf},
};

/// The plist keys that carry the version; the installer writes the same text under both.
const VERSION_KEYS: [&str; 2] = ["CFBundleShortVersionString", "CFBundleVersion"];

/// The `Info.plist` of the `.app` bundle `executable` runs from (`X.app/Contents/MacOS/orin`).
pub fn info_plist(executable: &Path) -> Option<PathBuf> {
    let macos = executable.parent()?;
    let contents = macos.parent()?;
    let bundle = contents.parent()?;
    let in_bundle = macos.file_name()? == "MacOS"
        && contents.file_name()? == "Contents"
        && bundle.extension()? == "app";
    in_bundle.then(|| contents.join("Info.plist"))
}

/// `plist` with every version key's value set to `version`, or `None` when a key is missing or
/// its next element isn't a `<string>`, so a plist Orin doesn't recognise is left alone.
pub fn with_version(plist: &str, version: &str) -> Option<String> {
    let mut text = plist.to_owned();
    for key in VERSION_KEYS {
        let after_key = text.find(&format!("<key>{key}</key>"))? + key.len() + "<key></key>".len();
        let value = text[after_key..].trim_start();
        let open =
            text.len() - value.len() + value.strip_prefix("<string>").map(|_| "<string>".len())?;
        let close = open + text[open..].find("</string>")?;
        text.replace_range(open..close, version);
    }
    Some(text)
}

/// Make the `Info.plist` of the bundle `executable` runs from show `version`.
pub fn sync(executable: &Path, version: &semver::Version) -> io::Result<Registration> {
    let Some(path) = info_plist(executable) else {
        return Ok(Registration::NotInstalled);
    };
    let plist = match fs::read_to_string(&path) {
        Ok(plist) => plist,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            return Ok(Registration::NotInstalled);
        }
        Err(error) => return Err(error),
    };
    let updated = with_version(&plist, &version.to_string()).ok_or_else(|| {
        let message = format!("{} has no version to update", path.display());
        io::Error::new(io::ErrorKind::InvalidData, message)
    })?;
    if updated == plist {
        return Ok(Registration::Current);
    }
    write_replacing(&path, |file| file.write_all(updated.as_bytes()))?;
    Ok(Registration::Updated)
}

/// Have `write` fill a file beside `path`, then move it over `path`, so a failure never leaves half
/// a plist. A failure also deletes the file beside it.
fn write_replacing(path: &Path, write: impl FnOnce(&mut File) -> io::Result<()>) -> io::Result<()> {
    let folder = path
        .parent()
        .ok_or_else(|| io::Error::other("it is in no folder"))?;
    let mut staged = tempfile::Builder::new()
        .prefix("Info.plist.orin-update-")
        .tempfile_in(folder)?;
    write(staged.as_file_mut())?;
    // A temporary file is its maker's alone; the plist is read by everyone who may start Orin.
    fs::set_permissions(staged.path(), fs::metadata(path)?.permissions())?;
    staged.as_file().sync_all()?;
    staged.persist(path)?;
    Ok(())
}

#[cfg(test)]
mod tests;
