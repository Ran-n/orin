/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/10 07:32:38.905273
+ Revised: 	2026/12/10 07:32:38.905273
*/

//! A file signed with `sign-other` passes `minisign`'s check with its own comment, never Orin's
//! updater's, and Orin's own assets, checksums and signatures are refused.

use super::{comment, sign_other};
use orin_update::{
    signature::{
        generate,
        hashes::{FileHasher, Hashes},
        minisign::{self, accept},
        public_key,
    },
    target::{current_version, release_assets},
};
use std::{fs, io::Write, path::Path};

fn hashes_of(bytes: &[u8]) -> Hashes {
    let mut hasher = FileHasher::default();
    hasher.write_all(bytes).unwrap();
    hasher.finish()
}

fn new_key() -> (String, String) {
    let secret = generate().unwrap();
    let public = public_key(&secret).unwrap();
    (secret, public)
}

#[test]
fn unit_a_service_binary_is_signed_in_minisigns_format_with_its_own_comment() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder
        .path()
        .join("orin-backend-0.1.0-linux-x86_64-portable");
    fs::write(&file, b"a service binary").unwrap();
    let (secret, public) = new_key();
    sign_other(&secret, &file).unwrap();
    let text = fs::read_to_string(
        folder
            .path()
            .join("orin-backend-0.1.0-linux-x86_64-portable.minisig"),
    )
    .unwrap();
    let hashes = hashes_of(b"a service binary");
    let expected = comment("orin-backend-0.1.0-linux-x86_64-portable", &hashes.checksum);
    assert!(
        expected.starts_with("orin-file-v1 file:orin-backend-0.1.0-linux-x86_64-portable blake3:")
    );
    let accepted = accept(&[public.as_str()], &expected, &text).unwrap();
    assert!(accepted.verify_file(&hashes.prehash).is_ok());
    assert!(
        !folder
            .path()
            .join("orin-backend-0.1.0-linux-x86_64-portable.sig")
            .exists(),
        "only Orin's own assets get the older format"
    );
}

#[test]
fn unit_a_signature_made_here_never_passes_for_a_build_of_orin() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("service");
    fs::write(&file, b"bytes").unwrap();
    let (secret, public) = new_key();
    sign_other(&secret, &file).unwrap();
    let text = fs::read_to_string(folder.path().join("service.minisig")).unwrap();
    let as_release =
        minisign::comment(&current_version(), "service", &hashes_of(b"bytes").checksum);
    assert!(accept(&[public.as_str()], &as_release, &text).is_err());
}

#[test]
fn unit_orins_own_assets_checksums_and_signatures_are_refused_and_nothing_is_written() {
    let folder = tempfile::tempdir().unwrap();
    let (secret, _) = new_key();
    let own = release_assets(&current_version())
        .into_iter()
        .next()
        .unwrap();
    for name in [own.as_str(), "service.b3", "service.minisig", "service.sig"] {
        let file = folder.path().join(name);
        fs::write(&file, b"bytes").unwrap();
        assert!(sign_other(&secret, &file).is_err(), "{name}");
    }
    let written: Vec<_> = fs::read_dir(folder.path()).unwrap().collect();
    assert_eq!(written.len(), 4, "no signature was added");
}

#[test]
fn unit_a_missing_file_or_a_bad_key_signs_nothing() {
    let folder = tempfile::tempdir().unwrap();
    let missing = folder.path().join("missing");
    let refusal = sign_other(&new_key().0, &missing).unwrap_err();
    assert!(refusal.contains("couldn't be read"), "{refusal}");
    let file = folder.path().join("service");
    fs::write(&file, b"bytes").unwrap();
    let refusal = sign_other("not a key", &file).unwrap_err();
    assert!(refusal.ends_with("nothing was signed"), "{refusal}");
    assert!(!Path::new(&folder.path().join("service.minisig")).exists());
}
