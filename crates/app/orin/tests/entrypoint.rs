// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/12 15:12:10.485713
//+ Revised: 	2026/11/24 07:46:31.047112
// -----------------------------------------------------------------------------

//! The built `orin` as a user starts it from a terminal: what it prints, its exit status, and what it
//! writes. The window is the rendered tests' to drive.

#![cfg(feature = "desktop")]

use std::{
    path::Path,
    process::{Command, Output},
};

/// `orin` with `argument`, its log kept out of the real data folder.
fn run_logging_to(folder: &Path, argument: &str) -> Output {
    orin(folder, argument).output().unwrap()
}

fn orin(folder: &Path, argument: &str) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_orin"));
    command
        .arg(argument)
        .env_remove("ORIN_LOG")
        .env("ORIN_LOG_DIR", folder);
    command
}

/// The first line of `output`'s standard error, which must be a log line.
fn first_log_line(output: &Output) -> serde_json::Value {
    let error = String::from_utf8(output.stderr.clone()).unwrap();
    serde_json::from_str(error.lines().next().unwrap()).unwrap()
}

#[test]
fn contract_real_entrypoint_reports_help_and_manifest_version_without_opening_a_window() {
    let logs = tempfile::tempdir().unwrap();
    let output = run_logging_to(logs.path(), "--version");
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        format!("Orin {}\n", env!("CARGO_PKG_VERSION"))
    );
    let help = run_logging_to(logs.path(), "--help");
    assert!(help.status.success());
    assert_eq!(String::from_utf8(help.stdout).unwrap(), orin::startup::HELP);
}

#[test]
fn regression_asking_for_the_version_or_help_leaves_no_log() {
    let folder = tempfile::tempdir().unwrap();
    // Not created yet: opening the log would make it.
    let logs = folder.path().join("logs");
    for argument in ["--version", "-V", "--help", "-h"] {
        let output = run_logging_to(&logs, argument);
        assert!(output.status.success(), "{argument}");
        assert!(output.stderr.is_empty(), "{argument}: {output:?}");
        assert!(!logs.exists(), "{argument} made a log");
    }
}

#[test]
fn integration_invalid_startup_has_a_failure_status_and_structured_diagnostics() {
    let logs = tempfile::tempdir().unwrap();
    let output = run_logging_to(logs.path(), "--unknown");
    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
    let logged = first_log_line(&output);
    assert_eq!(logged["level"], "ERROR");
    assert_eq!(logged["target"], "orin::startup");
    let error = String::from_utf8(output.stderr).unwrap();
    assert!(error.contains("Run orin --help"));
    let log = std::fs::read_to_string(logs.path().join("orin.log")).unwrap();
    assert!(log.contains("Run orin --help"), "the log has it too");
}

#[test]
fn regression_a_mistyped_log_filter_is_reported_and_does_not_stop_orin() {
    let logs = tempfile::tempdir().unwrap();
    let output = orin(logs.path(), "--unknown")
        .env("ORIN_LOG", "orin=verbose")
        .output()
        .unwrap();
    let logged = first_log_line(&output);
    assert_eq!(logged["target"], "orin::logging");
    let error = String::from_utf8(output.stderr).unwrap();
    assert!(error.contains("Run orin --help"), "Orin went on: {error}");
}

#[test]
fn regression_libraries_are_not_searched_for_in_the_current_folder() {
    let logs = tempfile::tempdir().unwrap();
    let output = orin(logs.path(), "--unknown")
        .env("ORIN_LOG", "orin=debug")
        .output()
        .unwrap();
    let error = String::from_utf8(output.stderr).unwrap();
    assert!(error.contains("Library search restricted"), "{error}");
}

#[cfg(windows)]
#[test]
fn windows_executable_uses_gui_subsystem() {
    let executable = std::fs::read(env!("CARGO_BIN_EXE_orin")).unwrap();
    let pe_offset = u32::from_le_bytes(executable[0x3c..0x40].try_into().unwrap()) as usize;
    assert_eq!(&executable[pe_offset..pe_offset + 4], b"PE\0\0");
    let subsystem_offset = pe_offset + 24 + 68;
    let subsystem = u16::from_le_bytes(
        executable[subsystem_offset..subsystem_offset + 2]
            .try_into()
            .unwrap(),
    );
    assert_eq!(subsystem, 2, "Orin must not allocate a console at launch");
}
