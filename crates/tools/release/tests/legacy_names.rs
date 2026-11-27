// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 12:31:32.662118
//+ Revised: 	2026/11/18 18:40:20.330488
// -----------------------------------------------------------------------------

//! A release named the way the workflow names it still has every file an older copy looks for.
//!
//! The workflow names each binary with `orin-asset-name` (the portable name and `--legacy`), and
//! signs both. An 0.3.0 copy reads the legacy name, its `.b3` and its `.sig`; this test takes the
//! names the binary prints and checks that the parsed release answers each lookup.

use orin_update::{
    release::{Release, parse_github},
    target::{TARGETS, bridge_signature_name, checksum_name, current_version, signature_name},
};
use std::process::Command;

/// The portable name `orin-asset-name` prints for `target`.
fn portable_name(target: &str) -> String {
    printed_name(&[target])
}

/// The older name `orin-asset-name --legacy` prints for `target`.
fn legacy_name(target: &str) -> String {
    printed_name(&["--legacy", target])
}

/// What `orin-asset-name` prints with `arguments`, which must succeed.
fn printed_name(arguments: &[&str]) -> String {
    let output = Command::new(env!("CARGO_BIN_EXE_orin-asset-name"))
        .env_remove("ORIN_RELEASE_TARGET")
        .args(arguments)
        .output()
        .expect("run orin-asset-name");
    assert!(output.status.success(), "{arguments:?}: {output:?}");
    String::from_utf8(output.stdout).unwrap().trim().to_owned()
}

/// A GitHub-shaped release listing for `target` with every file the workflow publishes after
/// signing: both binaries, each with `.b3`, `.minisig` and the bridge `.sig`.
fn workflow_release(target: &str) -> Release {
    let portable = portable_name(target);
    let legacy = legacy_name(target);
    let version = current_version();
    let mut files = Vec::new();
    for name in [&portable, &legacy] {
        files.push(name.clone());
        files.push(checksum_name(name));
        files.push(signature_name(name));
        files.push(bridge_signature_name(name));
    }
    let assets: Vec<String> = files
        .iter()
        .map(|name| {
            format!(
                r#"{{"name":"{name}","browser_download_url":"https://github.com/Ran-n/orin/releases/download/v{version}/{name}"}}"#
            )
        })
        .collect();
    let json = format!(
        r#"{{"html_url":"https://github.com/Ran-n/orin/releases/tag/v{version}","tag_name":"v{version}","assets":[{}]}}"#,
        assets.join(",")
    );
    parse_github(&json).expect("the listing parses")
}

#[test]
fn integration_an_older_copys_lookup_finds_its_files_in_a_workflow_release() {
    for target in TARGETS {
        let release = workflow_release(target);
        let legacy = legacy_name(target);
        // What an 0.3.0 copy asks for: the file, its BLAKE3 checksum, and its `.sig` signature.
        for name in [
            legacy.clone(),
            checksum_name(&legacy),
            bridge_signature_name(&legacy),
        ] {
            assert!(
                release.asset(&name).is_some(),
                "{target}: the release has no {name}"
            );
        }
        // The new copies look for the portable name and its `.minisig`.
        let portable = portable_name(target);
        assert!(release.asset(&portable).is_some(), "{target}: {portable}");
        assert!(release.asset(&signature_name(&portable)).is_some());
        assert_ne!(portable, legacy, "{target}: the two names differ");
    }
}

/// Unknown targets are refused by the binary the test suite runs (instrumented for coverage), with
/// a message that names the target and lists the supported ones.
#[test]
fn integration_an_unknown_target_is_refused_with_the_supported_list() {
    let output = Command::new(env!("CARGO_BIN_EXE_orin-asset-name"))
        .arg("plan9-mips")
        .output()
        .expect("run orin-asset-name");
    assert!(!output.status.success());
    let message = String::from_utf8(output.stderr).unwrap();
    assert!(
        message.starts_with("Unknown target plan9-mips"),
        "{message}"
    );
    assert!(message.contains("linux-x86_64"), "{message}");
}

#[test]
fn integration_each_name_links_to_its_own_file() {
    let release = workflow_release("linux-x86_64");
    let legacy = legacy_name("linux-x86_64");
    let portable = portable_name("linux-x86_64");
    let legacy_url = release.asset(&legacy).expect("legacy asset").url.clone();
    let portable_url = release
        .asset(&portable)
        .expect("portable asset")
        .url
        .clone();
    assert!(legacy_url.ends_with(&format!("/{legacy}")), "{legacy_url}");
    assert!(
        portable_url.ends_with(&format!("/{portable}")),
        "{portable_url}"
    );
}
