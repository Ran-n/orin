// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/12 22:43:38.398387
//+ Revised: 	2026/11/24 07:48:30.900349
// -----------------------------------------------------------------------------

//! The release workflow and the updater share one naming rule: `orin-asset-name`, built the way
//! the workflow builds it, prints what `asset_name` computes.

use orin_update::target::{asset_name, current_version, installer_name, legacy_asset_name};
use std::{fs, path::PathBuf, process::Command, sync::OnceLock};

/// `orin-asset-name` built the way the release workflow builds it, for `linux-x86_64`; built once
/// for all the tests here.
fn release_binary() -> &'static PathBuf {
    static BINARY: OnceLock<PathBuf> = OnceLock::new();
    BINARY.get_or_init(build_release_binary)
}

fn build_release_binary() -> PathBuf {
    // A folder of its own, so the normal build isn't rebuilt without the variable; it is kept
    // between runs so only the first one compiles from scratch.
    let target_dir =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../target/release-target-test");
    let mut build = Command::new(env!("CARGO"));
    // `cargo llvm-cov` instruments what it builds through this, and cargo doesn't rebuild when it
    // changes: the binary would stay instrumented, and each later run would drop a
    // `default_*.profraw` into the crate.
    build.env_remove("RUSTC_WRAPPER");
    let status = build
        .args([
            "build",
            "--locked",
            "--quiet",
            "--no-default-features",
            "--bin",
            "orin-asset-name",
        ])
        .env("CARGO_TARGET_DIR", &target_dir)
        .env("ORIN_RELEASE_TARGET", "linux-x86_64")
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .status()
        .expect("run cargo");
    assert!(status.success());
    target_dir
        .join("debug")
        .join(format!("orin-asset-name{}", std::env::consts::EXE_SUFFIX))
}

/// Whether the release build succeeded with `arguments`, and what it printed.
fn run(arguments: &[&str]) -> (bool, String) {
    let output = Command::new(release_binary())
        .args(arguments)
        .env_remove("ORIN_RELEASE_TARGET")
        .output()
        .expect("run orin-asset-name");
    (
        output.status.success(),
        String::from_utf8(output.stdout).unwrap().trim().to_owned(),
    )
}

#[test]
fn integration_release_build_prints_its_compiled_in_target() {
    let version = current_version();
    assert_eq!(run(&[]), (true, asset_name(&version, "linux-x86_64")));
}

#[test]
fn integration_release_build_prints_the_workflows_explicit_target() {
    let version = current_version();
    assert_eq!(
        run(&["windows-x86_64"]),
        (true, asset_name(&version, "windows-x86_64"))
    );
}

#[test]
fn integration_release_build_prints_the_older_name_of_a_named_target() {
    // For copies from before the -portable names.
    let version = current_version();
    assert_eq!(
        run(&["--legacy", "windows-x86_64"]),
        (true, legacy_asset_name(&version, "windows-x86_64"))
    );
}

#[test]
fn integration_release_build_prints_the_older_name_of_its_compiled_in_target() {
    let version = current_version();
    assert_eq!(
        run(&["--legacy"]),
        (true, legacy_asset_name(&version, "linux-x86_64"))
    );
}

#[test]
fn integration_release_build_prints_the_installers_name() {
    let version = current_version();
    assert_eq!(
        run(&["--setup", "macos-aarch64"]),
        (true, installer_name(&version, "macos-aarch64"))
    );
}

#[test]
fn regression_the_release_build_is_not_instrumented_for_coverage() {
    // An instrumented binary carries the profiler's file variable; run without it set, it writes
    // into the folder it is run from.
    let scratch = tempfile::tempdir().unwrap();
    let ran = Command::new(release_binary())
        .env_remove("LLVM_PROFILE_FILE")
        .current_dir(scratch.path())
        .output()
        .expect("run orin-asset-name");
    assert!(ran.status.success());
    assert_eq!(fs::read_dir(scratch.path()).unwrap().count(), 0);
}
