// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/14 12:12:23.354398
//+ Revised: 	2026/11/18 09:38:02.392210
// -----------------------------------------------------------------------------

//! `orin-sign` as the release steps run it: a real process, real files, and the same checks
//! the updater makes.

use orin_update::{
    signature::{self, RELEASE_KEYS, hashes::hashes_of, minisign},
    target::current_version,
};

use std::{
    fs,
    io::Write,
    path::Path,
    process::{Command, Output, Stdio},
};

#[path = "update_sign/refusals.rs"]
mod refusals;

fn sign_tool(arguments: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_orin-sign"))
        .args(arguments)
        .output()
        .expect("run orin-sign")
}

/// `orin-sign` with `input` piped in, as a password manager hands over the key.
fn sign_tool_with_input(arguments: &[&str], input: &str) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_orin-sign"))
        .args(arguments)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("run orin-sign");
    child
        .stdin
        .take()
        .expect("piped input")
        .write_all(input.as_bytes())
        .expect("write the key");
    child.wait_with_output().expect("orin-sign finishes")
}

fn text(path: &Path) -> &str {
    path.to_str().expect("a UTF-8 temporary path")
}

fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).trim().to_owned()
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).trim().to_owned()
}

/// The two lines `orin-sign public` prints: the key in hex, and as `minisign -P` takes it.
fn printed_keys(output: &Output) -> (String, String) {
    let printed = stdout(output);
    let (hex, minisign) = printed.split_once('\n').expect("two lines");
    (hex.trim().to_owned(), minisign.trim().to_owned())
}

/// The updater's own check of `asset`'s `.minisig`, made by `orin-sign`, against `public`.
fn updater_accepts(asset: &Path, public: &str, bytes: &[u8]) -> bool {
    let name = asset.file_name().unwrap().to_str().unwrap();
    let text = fs::read_to_string(asset.with_file_name(format!("{name}.minisig"))).unwrap();
    let hashes = hashes_of(bytes);
    let comment = minisign::comment(&current_version(), name, &hashes.checksum);
    minisign::accept(&[public], &comment, &text)
        .and_then(|accepted| accepted.verify_file(&hashes.prehash))
        .is_ok()
}

/// Orin 0.3.0's check of `asset`'s `.sig`, which `orin-sign` still writes for those copies.
fn orin_0_3_0_accepts(asset: &Path, public: &str, bytes: &[u8]) -> bool {
    let name = asset.file_name().unwrap().to_str().unwrap();
    let text = fs::read_to_string(asset.with_file_name(format!("{name}.sig"))).unwrap();
    let statement =
        signature::bridge::statement(&current_version(), name, &hashes_of(bytes).checksum);
    signature::bridge::verify_any(&[public], &statement, &text).is_ok()
}

#[test]
fn integration_a_generated_key_signs_an_asset_the_updater_accepts() {
    let directory = tempfile::tempdir().unwrap();
    let secret = directory.path().join("release.key");
    let generated = sign_tool(&["keygen", text(&secret)]);
    assert!(generated.status.success(), "{}", stderr(&generated));
    let (public, minisign_form) = printed_keys(&generated);
    assert_eq!(public.len(), 64, "a public key is 32 bytes of hex");
    assert_eq!(minisign_form, minisign::public_key(&public).unwrap());
    assert_eq!(
        stdout(&sign_tool(&["public", text(&secret)])),
        stdout(&generated)
    );

    let version = current_version();
    let name = format!("orin-{version}-linux-x86_64");
    let asset = directory.path().join(&name);
    fs::write(&asset, b"a release binary").unwrap();
    let signed = sign_tool(&["sign", text(&secret), text(&asset)]);
    assert!(signed.status.success(), "{}", stderr(&signed));

    // The updater's own check: this version, this name, this file's bytes, the new key. And
    // the check of the Orin 0.3.0 copies still in use.
    assert!(updater_accepts(&asset, &public, b"a release binary"));
    assert!(orin_0_3_0_accepts(&asset, &public, b"a release binary"));
    // Changed after signing, the file no longer matches either signature.
    assert!(!updater_accepts(&asset, &public, b"other"));
    assert!(!orin_0_3_0_accepts(&asset, &public, b"other"));

    // Anyone can check the same file with a minisign tool and the printed key.
    let key = minisign_verify::PublicKey::from_base64(&minisign_form).unwrap();
    let minisig = directory.path().join(format!("{name}.minisig"));
    let signature = minisign_verify::Signature::from_file(&minisig).unwrap();
    assert!(key.verify(b"a release binary", &signature, false).is_ok());
    assert!(key.verify(b"other", &signature, false).is_err());

    // `verify` trusts only the key Orin is built with, never one made a moment ago.
    assert!(!RELEASE_KEYS.contains(&public.as_str()));
    let verified = sign_tool(&["verify", text(&asset)]);
    assert!(!verified.status.success());
    assert!(
        stderr(&verified).contains("isn't signed with Orin's release key"),
        "{}",
        stderr(&verified)
    );
}

#[test]
fn integration_a_key_piped_in_signs_without_resting_in_a_file() {
    let directory = tempfile::tempdir().unwrap();
    // The key as a password manager prints it: the hex, then a line break.
    let secret = format!("{}\n", "5a".repeat(32));
    let public = signature::public_key(secret.trim()).unwrap();
    let shown = sign_tool_with_input(&["public", "-"], &secret);
    assert!(shown.status.success(), "{}", stderr(&shown));
    assert_eq!(printed_keys(&shown).0, public);

    let version = current_version();
    let name = format!("orin-{version}-windows-x86_64.exe");
    let asset = directory.path().join(&name);
    fs::write(&asset, b"a release binary").unwrap();
    let signed = sign_tool_with_input(&["sign", "-", text(&asset)], &secret);
    assert!(signed.status.success(), "{}", stderr(&signed));
    assert!(updater_accepts(&asset, &public, b"a release binary"));
    assert!(orin_0_3_0_accepts(&asset, &public, b"a release binary"));
    // Only the asset and its signatures exist: the key was never written anywhere.
    let mut files: Vec<String> = fs::read_dir(directory.path())
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    files.sort();
    assert_eq!(
        files,
        [
            name.clone(),
            format!("{name}.minisig"),
            format!("{name}.sig")
        ]
    );

    // Nothing piped in, or something that isn't a key, is refused by name.
    let empty = sign_tool_with_input(&["sign", "-", text(&asset)], "");
    assert!(!empty.status.success());
    assert!(
        stderr(&empty).contains("the secret key"),
        "{}",
        stderr(&empty)
    );
}
