// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/25 13:56:39.717932
//+ Revised: 	2026/11/25 19:51:00.314118
// -----------------------------------------------------------------------------

//! Tests of renaming the new executable over the old one.

use super::*;
use std::{fs, path::PathBuf};

const OLD: &str = "the running version";
const NEW: &str = "the new version";

/// A folder with the executable `orin` in `installed`, and a download beside that folder.
fn scene() -> (tempfile::TempDir, PathBuf, PathBuf) {
    let folder = tempfile::tempdir().unwrap();
    let installed = folder.path().join("installed");
    fs::create_dir(&installed).unwrap();
    let executable = installed.join("orin");
    let new = folder.path().join("download");
    fs::write(&executable, OLD).unwrap();
    fs::write(&new, NEW).unwrap();
    (folder, executable, new)
}

fn names(folder: &Path) -> Vec<String> {
    fs::read_dir(folder)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect()
}

#[test]
fn unit_the_new_version_takes_the_old_ones_place_and_leaves_nothing_else() {
    let (_folder, executable, new) = scene();
    rename_over(&new, &executable).unwrap();
    assert_eq!(fs::read_to_string(&executable).unwrap(), NEW);
    assert_eq!(names(executable.parent().unwrap()), ["orin"]);
    assert!(new.exists(), "the download is deleted by whoever made it");
}

#[test]
fn unit_a_replacement_that_fails_leaves_the_old_version_and_nothing_else() {
    let (folder, executable, _) = scene();
    assert!(rename_over(&folder.path().join("missing"), &executable).is_err());
    assert_eq!(fs::read_to_string(&executable).unwrap(), OLD);
    assert_eq!(names(executable.parent().unwrap()), ["orin"]);
}

#[cfg(unix)]
#[test]
fn unit_the_new_version_can_be_started_like_the_old_one() {
    use std::os::unix::fs::PermissionsExt;
    let (_folder, executable, new) = scene();
    fs::set_permissions(&executable, fs::Permissions::from_mode(0o755)).unwrap();
    rename_over(&new, &executable).unwrap();
    let mode = fs::metadata(&executable).unwrap().permissions().mode();
    assert_eq!(mode & 0o777, 0o755);
}
