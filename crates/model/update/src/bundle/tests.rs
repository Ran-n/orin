// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 17:55:05.039316
//+ Revised: 	2026/11/25 19:50:56.763551
// -----------------------------------------------------------------------------

//! Tests of finding and correcting an `Orin.app`'s `Info.plist`.

use super::*;

const PLIST: &str = "<dict>\n    <key>CFBundleName</key>\n    <string>Orin</string>\n    \
<key>CFBundleShortVersionString</key>\n    <string>0.3.0</string>\n    \
<key>CFBundleVersion</key>\n    <string>0.3.0</string>\n</dict>\n";

fn bundle_executable(root: &Path) -> PathBuf {
    root.join("Orin.app")
        .join("Contents")
        .join("MacOS")
        .join("orin")
}

/// A bundle under `root` whose `Info.plist` holds `plist`; returns its executable.
fn bundle_with_plist(root: &Path, plist: &str) -> PathBuf {
    let executable = bundle_executable(root);
    fs::create_dir_all(executable.parent().unwrap()).unwrap();
    fs::write(info_plist(&executable).unwrap(), plist).unwrap();
    executable
}

#[test]
fn unit_the_plist_of_a_bundled_binary_is_found() {
    let executable = Path::new("/Users/me/Applications/Orin.app/Contents/MacOS/orin");
    let expected = PathBuf::from("/Users/me/Applications/Orin.app/Contents/Info.plist");
    assert_eq!(info_plist(executable), Some(expected));
}

#[test]
fn unit_a_binary_outside_a_bundle_has_no_plist() {
    for executable in [
        "/Users/me/Downloads/orin-0.3.0-macos-aarch64",
        "/Users/me/Orin/Contents/MacOS/orin",
        "/Users/me/Orin.app/Resources/MacOS/orin",
        "orin",
    ] {
        assert_eq!(info_plist(Path::new(executable)), None, "{executable}");
    }
}

#[test]
fn unit_both_version_keys_get_the_new_version() {
    let updated = with_version(PLIST, "0.4.1").unwrap();
    assert_eq!(updated, PLIST.replace("0.3.0", "0.4.1"));
    assert!(
        updated.contains("<string>Orin</string>"),
        "other values stay"
    );
}

#[test]
fn unit_a_plist_without_a_version_key_is_left_alone() {
    let without = PLIST.replace(
        "<key>CFBundleVersion</key>\n    <string>0.3.0</string>\n",
        "",
    );
    assert_eq!(with_version(&without, "0.4.1"), None);
}

#[test]
fn unit_a_version_key_followed_by_another_key_is_not_rewritten() {
    let odd = "<key>CFBundleShortVersionString</key><key>CFBundleName</key><string>Orin</string>\
               <key>CFBundleVersion</key><string>0.3.0</string>";
    assert_eq!(with_version(odd, "0.4.1"), None);
}

#[test]
fn integration_sync_rewrites_an_old_plist_then_finds_it_current() {
    let root = tempfile::tempdir().unwrap();
    let executable = bundle_with_plist(root.path(), PLIST);
    let version = semver::Version::new(0, 4, 1);

    assert_eq!(sync(&executable, &version).unwrap(), Registration::Updated);
    assert_eq!(sync(&executable, &version).unwrap(), Registration::Current);

    let plist = info_plist(&executable).unwrap();
    assert_eq!(
        fs::read_to_string(&plist).unwrap(),
        PLIST.replace("0.3.0", "0.4.1")
    );
    let left = fs::read_dir(plist.parent().unwrap()).unwrap().count();
    assert_eq!(left, 2, "MacOS and Info.plist only: no staged file is left");
}

#[test]
fn integration_sync_without_a_bundle_or_plist_does_nothing() {
    let root = tempfile::tempdir().unwrap();
    let version = semver::Version::new(0, 4, 1);
    let loose = root.path().join("orin");
    assert_eq!(sync(&loose, &version).unwrap(), Registration::NotInstalled);
    let without_plist = bundle_executable(root.path());
    assert_eq!(
        sync(&without_plist, &version).unwrap(),
        Registration::NotInstalled
    );
}

#[test]
fn integration_sync_reports_a_plist_without_a_version_as_an_error() {
    let root = tempfile::tempdir().unwrap();
    let executable = bundle_with_plist(root.path(), "<dict></dict>");
    let error = sync(&executable, &semver::Version::new(0, 4, 1)).unwrap_err();
    assert_eq!(error.kind(), io::ErrorKind::InvalidData);
}

#[test]
fn regression_a_plist_that_cannot_be_written_whole_leaves_no_staged_file() {
    // Only a failed rename cleaned up: a full disk left half an `Info.plist.orin-update` in the bundle.
    let root = tempfile::tempdir().unwrap();
    let executable = bundle_with_plist(root.path(), PLIST);
    let plist = info_plist(&executable).unwrap();
    let written = write_replacing(&plist, |file| {
        file.write_all(b"<dict>")?;
        Err(io::Error::other("the disk is full"))
    });
    assert!(written.is_err());
    assert_eq!(fs::read_to_string(&plist).unwrap(), PLIST);
    let left = fs::read_dir(plist.parent().unwrap()).unwrap().count();
    assert_eq!(left, 2, "MacOS and Info.plist only");
}

#[cfg(unix)]
#[test]
fn unit_a_rewritten_plist_can_be_read_by_whoever_could_before() {
    // A temporary file is readable by its maker only, and it becomes the plist.
    use std::os::unix::fs::PermissionsExt;
    let root = tempfile::tempdir().unwrap();
    let executable = bundle_with_plist(root.path(), PLIST);
    let plist = info_plist(&executable).unwrap();
    fs::set_permissions(&plist, fs::Permissions::from_mode(0o644)).unwrap();
    sync(&executable, &semver::Version::new(0, 4, 1)).unwrap();
    let mode = fs::metadata(&plist).unwrap().permissions().mode();
    assert_eq!(mode & 0o777, 0o644);
}
