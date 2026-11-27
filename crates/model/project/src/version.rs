// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/11 17:34:18.194301
//+ Revised: 	2026/11/25 21:05:27.537357
// -----------------------------------------------------------------------------

//! File identities prevent saving over replaced or retargeted documents.
//!
//! Doesn't own: comparing the text, which a save does as well (`saving.rs`).

use super::{ProjectError, io_error};
use std::{
    fs::File,
    path::{Path, PathBuf},
    time::SystemTime,
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileVersion {
    canonical_path: PathBuf,
    /// `None` for a file just written that couldn't be looked at again.
    stamp: Option<Stamp>,
}

/// What tells one state of a file from another without reading it.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Stamp {
    modified: Option<SystemTime>,
    created: Option<SystemTime>,
    length: u64,
    identity: (u64, u64),
}

impl FileVersion {
    pub(super) fn capture(path: &Path, file: &File) -> Result<Self, ProjectError> {
        let metadata = file.metadata().map_err(|error| io_error(path, error))?;
        Ok(Self {
            canonical_path: path.into(),
            stamp: Some(Stamp {
                modified: metadata.modified().ok(),
                created: metadata.created().ok(),
                length: metadata.len(),
                identity: identity(file, &metadata).map_err(|error| io_error(path, error))?,
            }),
        })
    }

    /// The version of a file at `path` that couldn't be looked at.
    pub(super) fn unknown(path: &Path) -> Self {
        Self {
            canonical_path: path.into(),
            stamp: None,
        }
    }

    /// Whether `other` is a version of the same file.
    pub(crate) fn is_of_same_file(&self, other: &Self) -> bool {
        self.canonical_path == other.canonical_path
    }

    /// Whether `other` may be the same version: the same file, in the same state as far as both
    /// are known. Whoever decides by it also compares the text.
    pub fn matches(&self, other: &Self) -> bool {
        let same_state = match (&self.stamp, &other.stamp) {
            (Some(known), Some(stamp)) => known == stamp,
            _ => true,
        };
        self.is_of_same_file(other) && same_state
    }
}

#[cfg(unix)]
fn identity(_: &File, metadata: &std::fs::Metadata) -> std::io::Result<(u64, u64)> {
    use std::os::unix::fs::MetadataExt;
    Ok((metadata.dev(), metadata.ino()))
}

#[cfg(windows)]
fn identity(file: &File, _: &std::fs::Metadata) -> std::io::Result<(u64, u64)> {
    use std::os::windows::io::AsRawHandle;
    use windows_sys::Win32::Storage::FileSystem::{
        BY_HANDLE_FILE_INFORMATION, GetFileInformationByHandle,
    };
    let mut information = std::mem::MaybeUninit::<BY_HANDLE_FILE_INFORMATION>::zeroed();
    // SAFETY: the open File owns a live handle; the OS initializes this output on success.
    let success =
        unsafe { GetFileInformationByHandle(file.as_raw_handle(), information.as_mut_ptr()) };
    if success == 0 {
        return Err(std::io::Error::last_os_error());
    }
    // SAFETY: the successful API call initialized the complete information structure.
    let information = unsafe { information.assume_init() };
    let index =
        (u64::from(information.nFileIndexHigh) << 32) | u64::from(information.nFileIndexLow);
    Ok((u64::from(information.dwVolumeSerialNumber), index))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unit_versions_match_as_far_as_they_are_known() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("file");
        let version = |text: &str| {
            std::fs::write(&path, text).unwrap();
            FileVersion::capture(&path, &File::open(&path).unwrap()).unwrap()
        };
        let (short, long) = (version("a"), version("longer"));
        assert!(short.matches(&short) && !short.matches(&long));
        let unknown = FileVersion::unknown(&path);
        assert!(unknown.matches(&long) && long.matches(&unknown));
        assert!(!FileVersion::unknown(Path::new("other")).matches(&long));
    }
}
