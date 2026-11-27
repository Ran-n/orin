// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/25 14:18:18.190309
//+ Revised: 	2026/11/25 19:51:02.780506
// -----------------------------------------------------------------------------

//! `orin-asset-name` as the release workflow runs it: a real process and its exit status.

use std::process::{Command, Output};

fn asset_name(arguments: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_orin-asset-name"))
        .args(arguments)
        .output()
        .expect("run orin-asset-name")
}

#[test]
fn regression_arguments_it_would_not_use_are_refused() {
    // `linux-x86_64 --legacy` printed the portable name with status 0, so a step that had its
    // arguments the wrong way round published the wrong name.
    for arguments in [
        ["linux-x86_64", "--legacy"].as_slice(),
        &["--legacy", "linux-x86_64", "--setup"],
        &["linux-x86_64", "windows-x86_64"],
        &["--legacy", "--setup", "linux-x86_64"],
    ] {
        let output = asset_name(arguments);
        assert!(!output.status.success(), "{arguments:?}");
        assert!(output.stdout.is_empty(), "{arguments:?} printed a name");
        let reason = String::from_utf8_lossy(&output.stderr);
        assert!(reason.starts_with("Usage: orin-asset-name"), "{reason}");
    }
}

#[test]
fn integration_the_form_goes_before_the_target() {
    let legacy = asset_name(&["--legacy", "linux-x86_64"]);
    assert!(legacy.status.success());
    let name = String::from_utf8_lossy(&legacy.stdout);
    assert!(name.trim().ends_with("-linux-x86_64"), "{name}");
}
