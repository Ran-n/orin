// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 15:28:17.521796
//+ Revised: 	2026/11/27 02:22:09.006628
// -----------------------------------------------------------------------------

//! Signing and verifying an asset with keys generated for the test: a file signed with a key is
//! accepted by that key, refused by any other, and refused once the file or a signature changes.

use super::{sign_asset, verify_asset, write_all_beside};
use orin_update::{
    signature::{generate, public_key},
    target::{current_version, release_assets},
};
use std::{
    fs,
    path::{Path, PathBuf},
};

const BYTES: &[u8] = b"a release binary";

/// A new secret key and its public half.
fn new_key() -> (String, String) {
    let secret = generate().unwrap();
    let public = public_key(&secret).unwrap();
    (secret, public)
}

/// An asset named the way the release steps name it, holding `BYTES`, inside `folder`.
fn asset_in(folder: &Path) -> PathBuf {
    let asset = folder.join(format!("orin-{}-linux-x86_64", current_version()));
    fs::write(&asset, BYTES).unwrap();
    asset
}

/// The file `suffix` is appended to, beside `asset`: its `.minisig` or its `.sig`.
fn beside(asset: &Path, suffix: &str) -> PathBuf {
    let name = asset.file_name().unwrap().to_str().unwrap();
    asset.with_file_name(format!("{name}{suffix}"))
}

/// Sign `asset` with a new key and return the public half of that key.
fn signed_with_new_key(asset: &Path) -> String {
    let (secret, public) = new_key();
    sign_asset(&secret, asset).unwrap();
    public
}

/// The refusal `verify_asset` gives for `asset` checked against `keys`.
fn refusal_of(asset: &Path, keys: &[&str]) -> String {
    verify_asset(asset, keys).unwrap_err()
}

#[test]
fn unit_an_asset_signed_with_a_key_is_accepted_by_that_key() {
    let folder = tempfile::tempdir().unwrap();
    let asset = asset_in(folder.path());
    let public = signed_with_new_key(&asset);
    assert_eq!(verify_asset(&asset, &[public.as_str()]), Ok(()));
}

#[test]
fn unit_an_asset_is_refused_by_a_key_it_was_not_signed_with() {
    let folder = tempfile::tempdir().unwrap();
    let asset = asset_in(folder.path());
    signed_with_new_key(&asset);
    let (_, other) = new_key();
    let refusal = refusal_of(&asset, &[other.as_str()]);
    assert!(
        refusal.contains("isn't signed with Orin's release key"),
        "{refusal}"
    );
}

#[test]
fn unit_a_changed_asset_fails_its_minisign_check() {
    let folder = tempfile::tempdir().unwrap();
    let asset = asset_in(folder.path());
    let public = signed_with_new_key(&asset);
    fs::write(&asset, b"a changed binary").unwrap();
    // Without the bridge signature too: the refusal is the minisign check's, made before it.
    fs::remove_file(beside(&asset, ".sig")).unwrap();
    let refusal = refusal_of(&asset, &[public.as_str()]);
    assert!(
        refusal.contains("isn't signed with Orin's release key"),
        "{refusal}"
    );
}

#[test]
fn unit_a_missing_bridge_signature_is_refused_after_the_minisign_check_passes() {
    let folder = tempfile::tempdir().unwrap();
    let asset = asset_in(folder.path());
    let public = signed_with_new_key(&asset);
    fs::remove_file(beside(&asset, ".sig")).unwrap();
    let refusal = refusal_of(&asset, &[public.as_str()]);
    assert!(refusal.contains("couldn't be read"), "{refusal}");
}

#[test]
fn unit_a_tampered_bridge_signature_is_refused() {
    let folder = tempfile::tempdir().unwrap();
    let asset = asset_in(folder.path());
    let public = signed_with_new_key(&asset);
    fs::write(beside(&asset, ".sig"), "not a signature").unwrap();
    refusal_of(&asset, &[public.as_str()]);
}

#[test]
fn unit_an_asset_of_another_version_is_not_signed() {
    let folder = tempfile::tempdir().unwrap();
    let asset = folder.path().join("orin-0.0.1-linux-x86_64");
    fs::write(&asset, BYTES).unwrap();
    let (secret, _) = new_key();
    let refusal = sign_asset(&secret, &asset).unwrap_err();
    assert!(refusal.contains("isn't an asset of Orin"), "{refusal}");
    assert!(!beside(&asset, ".minisig").exists());
}

#[test]
fn unit_a_path_without_a_file_name_is_refused() {
    let (secret, _) = new_key();
    let refusal = sign_asset(&secret, Path::new("")).unwrap_err();
    assert!(refusal.contains("has no usable file name"), "{refusal}");
}

#[test]
fn unit_an_asset_that_cannot_be_read_is_refused_before_anything_is_written() {
    let folder = tempfile::tempdir().unwrap();
    let asset = folder
        .path()
        .join(format!("orin-{}-linux-x86_64", current_version()));
    let (secret, _) = new_key();
    let refusal = sign_asset(&secret, &asset).unwrap_err();
    assert!(refusal.contains("couldn't be read"), "{refusal}");
    assert!(!beside(&asset, ".minisig").exists());
}

#[test]
fn regression_only_the_assets_of_this_version_are_signed() {
    let version = current_version();
    let folder = tempfile::tempdir().unwrap();
    let (secret, _) = new_key();
    for name in [
        format!("orin-{version}-linux-x86_64.b3"),
        format!("orin-{version}-linux-x86_64.minisig"),
        format!("orin-{version}-rc.1-linux-x86_64"),
        format!("orin-{version}-plan9-mips"),
    ] {
        let path = folder.path().join(&name);
        fs::write(&path, BYTES).unwrap();
        let refusal = sign_asset(&secret, &path).unwrap_err();
        assert!(refusal.contains("isn't an asset of Orin"), "{refusal}");
        assert!(!beside(&path, ".minisig").exists(), "{name}");
    }
}

#[test]
fn unit_every_asset_of_a_release_is_signed() {
    let folder = tempfile::tempdir().unwrap();
    let (secret, public) = new_key();
    for name in release_assets(&current_version()) {
        let path = folder.path().join(&name);
        fs::write(&path, BYTES).unwrap();
        assert_eq!(sign_asset(&secret, &path), Ok(()), "{name}");
        assert_eq!(verify_asset(&path, &[public.as_str()]), Ok(()), "{name}");
    }
}

#[test]
fn regression_a_signature_that_cannot_be_placed_leaves_no_half_signed_asset() {
    // The bridge signature's name is taken by a folder, so it can't be placed. The minisig written
    // before it must not stay: a half-signed asset would look signed to the next reader.
    let folder = tempfile::tempdir().unwrap();
    let asset = asset_in(folder.path());
    fs::create_dir(beside(&asset, ".sig")).unwrap();
    let (secret, _) = new_key();
    let refusal = sign_asset(&secret, &asset).unwrap_err();
    assert!(refusal.contains(".sig"), "{refusal}");
    assert!(
        !beside(&asset, ".minisig").exists(),
        "a half-signed asset was left"
    );
}

#[test]
fn unit_both_signature_files_are_written_when_both_can_be_placed() {
    let folder = tempfile::tempdir().unwrap();
    let asset = asset_in(folder.path());
    let (secret, _) = new_key();
    sign_asset(&secret, &asset).unwrap();
    assert!(beside(&asset, ".minisig").is_file());
    assert!(beside(&asset, ".sig").is_file());
}

#[test]
fn regression_signing_again_that_fails_puts_the_old_signature_back() {
    // The new minisig replaced the old one, and taking it back deleted it: the asset that was
    // signed was left with no signature at all.
    let folder = tempfile::tempdir().unwrap();
    let asset = asset_in(folder.path());
    fs::write(beside(&asset, ".minisig"), "the old signature").unwrap();
    fs::create_dir(beside(&asset, ".sig")).unwrap();
    let (secret, _) = new_key();
    let refusal = sign_asset(&secret, &asset).unwrap_err();
    assert!(refusal.contains(".sig"), "{refusal}");
    let kept = fs::read_to_string(beside(&asset, ".minisig")).unwrap();
    assert_eq!(kept, "the old signature");
}

#[cfg(unix)]
#[test]
fn regression_a_signature_that_cannot_be_read_is_not_taken_for_none() {
    // Its bytes couldn't be kept, so taking the new one back deleted the old one.
    use std::os::unix::fs::PermissionsExt;
    let folder = tempfile::tempdir().unwrap();
    let asset = asset_in(folder.path());
    let old = beside(&asset, ".minisig");
    fs::write(&old, "the old signature").unwrap();
    fs::set_permissions(&old, fs::Permissions::from_mode(0o200)).unwrap();
    if fs::read(&old).is_ok() {
        // Run as root, which reads any file: there is no unreadable signature to test with.
        return;
    }
    fs::create_dir(beside(&asset, ".sig")).unwrap();
    let (secret, _) = new_key();
    let refusal = sign_asset(&secret, &asset).unwrap_err();
    assert!(refusal.contains(".minisig"), "{refusal}");
    fs::set_permissions(&old, fs::Permissions::from_mode(0o600)).unwrap();
    assert_eq!(fs::read_to_string(&old).unwrap(), "the old signature");
}

#[cfg(windows)]
#[test]
fn regression_a_signature_replaced_before_another_failed_is_put_back() {
    // The minisig is placed over the old one; the sig then can't replace a read-only file, and
    // taking the minisig back must give the old bytes back, not leave none.
    let folder = tempfile::tempdir().unwrap();
    let asset = asset_in(folder.path());
    let (old, sig) = (beside(&asset, ".minisig"), beside(&asset, ".sig"));
    fs::write(&old, "the old signature").unwrap();
    fs::write(&sig, "the old bridge signature").unwrap();
    let mut read_only = fs::metadata(&sig).unwrap().permissions();
    read_only.set_readonly(true);
    fs::set_permissions(&sig, read_only.clone()).unwrap();
    let (secret, _) = new_key();
    let refusal = sign_asset(&secret, &asset).unwrap_err();
    assert!(refusal.contains(".sig"), "{refusal}");
    assert_eq!(fs::read_to_string(&old).unwrap(), "the old signature");
    #[expect(
        clippy::permissions_set_readonly_false,
        reason = "Windows only: lets the folder go"
    )]
    read_only.set_readonly(false);
    fs::set_permissions(&sig, read_only).unwrap();
}

#[test]
fn regression_the_files_written_are_named_only_once_all_are_in_place() {
    // Each was printed as it was placed, so a failure after the first named a file it took back.
    // The paths now come back only on success; the failure is the next test's.
    let folder = tempfile::tempdir().unwrap();
    let asset = asset_in(folder.path());
    let files = [
        ("one".to_owned(), "1".to_owned()),
        ("two".to_owned(), "2".to_owned()),
    ];
    let written = write_all_beside(&asset, files).unwrap();
    assert_eq!(
        written,
        [folder.path().join("one"), folder.path().join("two")]
    );
}

#[test]
fn regression_a_file_that_cannot_be_placed_takes_back_the_one_placed_before_it() {
    // Every platform reaches the rename: the second file's folder isn't there, so it can be
    // read (as absent) but not placed, and the first is taken back.
    let folder = tempfile::tempdir().unwrap();
    let asset = asset_in(folder.path());
    let files = [
        ("first".to_owned(), "1".to_owned()),
        ("missing-folder/second".to_owned(), "2".to_owned()),
    ];
    let refusal = write_all_beside(&asset, files).unwrap_err();
    assert!(refusal.contains("second"), "{refusal}");
    assert!(!folder.path().join("first").exists(), "taken back");
}
