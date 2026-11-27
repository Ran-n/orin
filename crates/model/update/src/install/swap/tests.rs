// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/23 16:49:42.925745
//+ Revised: 	2026/11/24 07:48:18.069858
// -----------------------------------------------------------------------------

//! Tests that a swap which fails at any point leaves an executable that can be started.

use super::*;
use std::path::PathBuf;

const OLD: &[u8] = b"the running version";
const NEW: &[u8] = b"the new version";

struct Scene {
    folder: tempfile::TempDir,
    executable: PathBuf,
    new: PathBuf,
}

/// A folder holding the running `orin.exe`, and a download elsewhere.
fn scene() -> Scene {
    let folder = tempfile::tempdir().unwrap();
    let installed = folder.path().join("installed");
    fs::create_dir(&installed).unwrap();
    let executable = installed.join("orin.exe");
    let new = folder.path().join("download");
    fs::write(&executable, OLD).unwrap();
    fs::write(&new, NEW).unwrap();
    Scene {
        folder,
        executable,
        new,
    }
}

impl Scene {
    fn swap(&self, replace: impl FnOnce(&Path) -> io::Result<()>) -> Result<(), UpdateError> {
        swap(&self.new, &self.executable, replace)
    }

    /// The names beside the executable, the executable's included.
    fn names(&self) -> Vec<String> {
        fs::read_dir(self.executable.parent().unwrap())
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
            .collect()
    }

    /// Only the executable is left, holding `bytes`.
    fn assert_only_executable(&self, bytes: &[u8]) {
        assert_eq!(fs::read(&self.executable).unwrap(), bytes);
        assert_eq!(self.names(), ["orin.exe"], "no backup is left");
    }
}

#[test]
fn unit_a_swap_puts_the_new_version_in_place_and_drops_the_backup() {
    let scene = scene();
    let executable = scene.executable.clone();
    let swapped = scene.swap(|new| {
        let folder = executable.parent().unwrap();
        assert_eq!(fs::read_dir(folder).unwrap().count(), 2, "backed up first");
        fs::copy(new, &executable).map(drop)
    });
    assert_eq!(swapped, Ok(()));
    scene.assert_only_executable(NEW);
}

#[test]
fn regression_a_swap_that_fails_after_moving_the_old_version_away_puts_it_back() {
    // What `self_replace` does on Windows: the old one is gone, then the copy fails.
    let scene = scene();
    let executable = scene.executable.clone();
    let failed = scene.swap(|_| {
        fs::remove_file(&executable)?;
        Err(io::Error::other("the disk is full"))
    });
    assert_eq!(
        failed,
        Err(UpdateError::Replace {
            path: scene.executable.display().to_string(),
            reason: "the disk is full".into(),
        })
    );
    scene.assert_only_executable(OLD);
}

#[test]
fn unit_a_swap_that_fails_before_moving_anything_leaves_the_old_version() {
    let scene = scene();
    assert!(scene.swap(|_| Err(io::Error::other("denied"))).is_err());
    scene.assert_only_executable(OLD);
}

#[test]
fn unit_a_new_version_that_vanishes_counts_as_a_failure() {
    let scene = scene();
    let executable = scene.executable.clone();
    // A virus scanner that takes the new file away the moment it lands.
    assert!(scene.swap(|_| fs::remove_file(&executable)).is_err());
    scene.assert_only_executable(OLD);
}

#[test]
fn unit_nothing_is_replaced_when_no_backup_can_be_made() {
    let scene = scene();
    let missing = scene.folder.path().join("no-such-folder").join("orin.exe");
    let result = swap(&scene.new, &missing, |_| {
        panic!("replaced without a backup")
    });
    assert!(
        matches!(result, Err(UpdateError::Replace { .. })),
        "{result:?}"
    );
}

#[test]
fn unit_a_version_that_cannot_be_put_back_is_kept_and_named() {
    let scene = scene();
    // Something is in the way of the old version: a folder is never replaced by a file.
    let backup = back_up(&scene.executable).unwrap();
    fs::remove_file(&scene.executable).unwrap();
    fs::create_dir(&scene.executable).unwrap();
    fs::write(scene.executable.join("in the way"), "").unwrap();
    let failed = backup.persist(&scene.executable).unwrap_err();
    let reason = keep(failed, &io::Error::other("the disk is full"));
    let kept = reason
        .strip_prefix("the disk is full; a copy of it is at ")
        .expect("the copy is named");
    assert_eq!(fs::read(kept).unwrap(), OLD);
}

#[cfg(unix)]
#[test]
fn unit_a_version_put_back_can_still_be_started() {
    use std::os::unix::fs::PermissionsExt;
    let scene = scene();
    fs::set_permissions(&scene.executable, fs::Permissions::from_mode(0o755)).unwrap();
    let executable = scene.executable.clone();
    let failed = scene.swap(|_| {
        fs::remove_file(&executable)?;
        Err(io::Error::other("the disk is full"))
    });
    assert!(failed.is_err());
    let mode = fs::metadata(&scene.executable)
        .unwrap()
        .permissions()
        .mode();
    assert_eq!(mode & 0o777, 0o755);
}
