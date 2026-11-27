// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 12:25:51.348863
//+ Revised: 	2026/11/25 19:51:02.891234
// -----------------------------------------------------------------------------

//! What the signing tool refuses, and the keys the README publishes.

use super::*;

#[test]
fn integration_keygen_never_overwrites_a_key() {
    let directory = tempfile::tempdir().unwrap();
    let secret = directory.path().join("release.key");
    assert!(sign_tool(&["keygen", text(&secret)]).status.success());
    let first = fs::read_to_string(&secret).unwrap();
    let again = sign_tool(&["keygen", text(&secret)]);
    assert!(!again.status.success(), "a second keygen must refuse");
    assert!(stderr(&again).contains("couldn't be created"));
    assert_eq!(fs::read_to_string(&secret).unwrap(), first);
}

#[test]
fn integration_wrong_inputs_are_refused_with_a_reason() {
    let directory = tempfile::tempdir().unwrap();
    let secret = directory.path().join("release.key");
    assert!(sign_tool(&["keygen", text(&secret)]).status.success());

    // An asset of another version: signing it from this checkout would vouch for the wrong build.
    let other = directory.path().join("orin-999.0.0-linux-x86_64");
    fs::write(&other, b"binary").unwrap();
    let refused = sign_tool(&["sign", text(&secret), text(&other)]);
    assert!(!refused.status.success());
    assert!(
        stderr(&refused).contains("isn't an asset of Orin"),
        "{}",
        stderr(&refused)
    );
    for extension in ["sig", "minisig"] {
        let written = format!("orin-999.0.0-linux-x86_64.{extension}");
        assert!(!directory.path().join(written).exists());
    }

    let missing_key = sign_tool(&["sign", text(&directory.path().join("no.key")), text(&other)]);
    assert!(!missing_key.status.success());
    assert!(stderr(&missing_key).contains("couldn't be read"));

    let name = format!("orin-{}-linux-x86_64", current_version());
    let unsigned = directory.path().join(name);
    fs::write(&unsigned, b"binary").unwrap();
    let no_signature = sign_tool(&["verify", text(&unsigned)]);
    assert!(!no_signature.status.success());
    assert!(stderr(&no_signature).contains("couldn't be read"));

    for arguments in [
        &[][..],
        &["sign"][..],
        &["sign", "key"][..],
        &["frobnicate"][..],
    ] {
        let usage = sign_tool(arguments);
        assert!(!usage.status.success(), "{arguments:?}");
        assert!(stderr(&usage).starts_with("Usage:"), "{arguments:?}");
    }
}

#[test]
fn contract_the_readme_publishes_the_keys_orin_is_built_with() {
    let printed = sign_tool(&["keys"]);
    assert!(printed.status.success(), "{}", stderr(&printed));
    let keys: Vec<String> = stdout(&printed).lines().map(str::to_owned).collect();
    let built_in: Vec<String> = RELEASE_KEYS
        .iter()
        .map(|key| minisign::public_key(key).unwrap())
        .collect();
    assert_eq!(keys, built_in);
    // Someone checking a download by hand copies the key from the README.
    let readme =
        fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../README.md")).unwrap();
    for key in keys {
        assert!(readme.contains(&key), "README.md is missing {key}");
    }
}

#[test]
fn regression_a_bad_key_is_said_to_have_signed_nothing_only_when_signing() {
    // `public` signs nothing in any case, and said so as if it had been about to.
    let directory = tempfile::tempdir().unwrap();
    let shown = sign_tool_with_input(&["public", "-"], "not a key");
    assert!(!shown.status.success());
    assert_eq!(stderr(&shown), "the secret key isn't 64 hex digits");

    let asset = directory
        .path()
        .join(format!("orin-{}-linux-x86_64", current_version()));
    fs::write(&asset, b"a release binary").unwrap();
    let signed = sign_tool_with_input(&["sign", "-", text(&asset)], "not a key");
    assert!(!signed.status.success());
    assert_eq!(
        stderr(&signed),
        "the secret key isn't 64 hex digits; nothing was signed"
    );
}
