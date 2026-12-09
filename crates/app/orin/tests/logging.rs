/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/17 21:40:33.631115
+ Revised: 	2026/12/02 16:35:21.870023
*/

//! The log file: lines reach it, a full one is moved aside at start-up, a folder that can't hold
//! it doesn't stop the app, and a panic leaves one line naming its thread.
//!
//! The global subscriber can be set once per process, so one test sets it and checks everything
//! that needs it; the file helpers are checked on their own.

use std::{fs, thread};

use orin::logging::{LOG_FILE_NAME, ROTATE_AT, init_in, log_path, open_log};

#[test]
fn integration_lines_and_panics_reach_the_log_file() {
    let folder = tempfile::tempdir().unwrap();
    init_in(Some(folder.path().to_owned())).unwrap();
    assert_eq!(
        log_path(),
        Some(folder.path().join(LOG_FILE_NAME).as_path())
    );
    tracing::info!(target: "orin::test", "ORIN_LOG_FILE_MARKER");
    let panicked = thread::Builder::new()
        .name("orin-panicking-worker".into())
        .spawn(|| panic!("ORIN_PANIC_MARKER"))
        .unwrap()
        .join();
    assert!(panicked.is_err());
    let log = fs::read_to_string(folder.path().join(LOG_FILE_NAME)).unwrap();
    assert!(log.contains("ORIN_LOG_FILE_MARKER"));
    let panics: Vec<_> = log
        .lines()
        .filter(|line| line.contains("\"orin::panic\""))
        .collect();
    assert_eq!(panics.len(), 1, "{log}");
    assert!(panics[0].contains("orin-panicking-worker"));
    assert!(panics[0].contains("ORIN_PANIC_MARKER"));
    assert!(panics[0].contains("logging.rs"));
    launch_values_stay_out_of_the_log(&folder.path().join(LOG_FILE_NAME));
}

/// An agent started with Settings › Agents › Launch's variables, and one whose wrapper isn't
/// there: the log names the variable and never its value.
fn launch_values_stay_out_of_the_log(log: &std::path::Path) {
    let launch = orin_agents::Launch {
        env: vec![("ORIN_SECRET_NAME".into(), "ORIN_SECRET_VALUE_42".into())],
        ..orin_agents::Launch::default()
    };
    let program = std::env::current_exe().unwrap();
    let command = launch.command(&program, &[]).unwrap();
    tracing::info!(target: "orin::test", ?launch, "launch made");
    let missing = orin_agents::Launch {
        wrapper: Some("no-such-wrapper-orin".into()),
        ..launch
    };
    let refusal = missing.command(&program, &[]).unwrap_err();
    tracing::warn!(target: "orin::test", error = %refusal, "agent start failed");
    drop(command);
    let written = fs::read_to_string(log).unwrap();
    assert!(written.contains("ORIN_SECRET_NAME"), "{written}");
    assert!(!written.contains("ORIN_SECRET_VALUE_42"), "{written}");
}

#[test]
fn unit_a_full_log_moves_to_dot_one_and_replaces_the_older_one() {
    let folder = tempfile::tempdir().unwrap();
    let log = folder.path().join(LOG_FILE_NAME);
    let old = folder.path().join(format!("{LOG_FILE_NAME}.1"));
    fs::write(&old, "older").unwrap();
    fs::write(&log, vec![b'x'; ROTATE_AT as usize + 1]).unwrap();
    open_log(folder.path()).unwrap();
    assert_eq!(fs::metadata(&old).unwrap().len(), ROTATE_AT + 1);
    assert_eq!(fs::metadata(&log).unwrap().len(), 0);
}

#[test]
fn unit_a_log_under_the_limit_is_appended_to() {
    let folder = tempfile::tempdir().unwrap();
    let log = folder.path().join(LOG_FILE_NAME);
    fs::write(&log, "kept\n").unwrap();
    let mut opened = open_log(folder.path()).unwrap();
    assert!(opened.unrotated.is_none());
    std::io::Write::write_all(&mut opened.file, b"added\n").unwrap();
    assert_eq!(fs::read_to_string(&log).unwrap(), "kept\nadded\n");
    assert!(!folder.path().join(format!("{LOG_FILE_NAME}.1")).exists());
}

#[test]
fn regression_a_full_log_that_cannot_be_moved_is_added_to() {
    let folder = tempfile::tempdir().unwrap();
    let log = folder.path().join(LOG_FILE_NAME);
    fs::write(&log, vec![b'x'; ROTATE_AT as usize + 1]).unwrap();
    // A folder in the way stands in for an `orin.log.1` another program holds open.
    let in_the_way = folder.path().join(format!("{LOG_FILE_NAME}.1"));
    fs::create_dir(&in_the_way).unwrap();
    fs::write(in_the_way.join("file"), "").unwrap();
    let mut opened = open_log(folder.path()).unwrap();
    assert!(opened.unrotated.is_some(), "and the run says so");
    std::io::Write::write_all(&mut opened.file, b"added").unwrap();
    // Added after what was there, followed by the note that it still couldn't be moved.
    let grown = fs::read(&log).unwrap();
    assert_eq!(&grown[ROTATE_AT as usize + 1..][..5], b"added");
    assert!(String::from_utf8_lossy(&grown).contains("could not be moved aside"));
}

#[test]
fn unit_a_folder_that_cannot_hold_the_log_is_an_error_not_a_panic() {
    let folder = tempfile::tempdir().unwrap();
    let not_a_folder = folder.path().join("file");
    fs::write(&not_a_folder, "").unwrap();
    assert!(open_log(&not_a_folder).is_err());
}
