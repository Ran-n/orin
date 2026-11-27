// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 12:25:48.991083
//+ Revised: 	2026/11/25 19:51:00.198390
// -----------------------------------------------------------------------------

//! Tests of finding and restarting the program; swapping and tidying have their own.

use super::*;

#[cfg(unix)]
mod unix;

/// A restart of nothing in particular that replaces process 4242.
fn restart() -> Relaunch {
    Relaunch {
        executable: PathBuf::from("orin"),
        project: None,
        settings: None,
        test_driver: false,
        replaces: 4242,
    }
}

fn command_line(relaunch: &Relaunch) -> String {
    let arguments = relaunch.arguments();
    let words: Vec<_> = arguments
        .iter()
        .map(|word| word.to_string_lossy())
        .collect();
    words.join(" ")
}

#[test]
fn unit_a_restart_reopens_the_project_and_settings() {
    let mut relaunch = restart();
    relaunch.project = Some("/work/app".into());
    assert_eq!(command_line(&relaunch), "--project /work/app --after 4242");
    relaunch.settings = Some("/tmp/s.json".into());
    assert_eq!(
        command_line(&relaunch),
        "--project /work/app --settings /tmp/s.json --after 4242"
    );
    relaunch.project = None;
    relaunch.test_driver = true;
    assert_eq!(
        command_line(&relaunch),
        "--settings /tmp/s.json --test-driver --after 4242"
    );
}

#[test]
fn contract_a_restart_always_names_the_process_to_wait_for() {
    // Older versions start newer ones with it, so neither its name nor its form can change.
    assert_eq!(command_line(&restart()), "--after 4242");
}

#[test]
fn regression_a_binary_replaced_since_it_started_is_told_apart() {
    let folder = tempfile::tempdir().unwrap();
    // macOS keeps the temporary folder behind a link, which is followed.
    let executable = folder.path().canonicalize().unwrap().join("orin");
    std::fs::write(&executable, "running").unwrap();
    assert_eq!(still_there(executable.clone()), Ok(executable.clone()));
    // What Linux calls the file of a program another window's update replaced.
    let replaced = folder.path().join("orin (deleted)");
    assert_eq!(still_there(replaced), Err(UpdateError::ReplacedMeanwhile));
    assert!(
        running_executable().is_ok(),
        "this test's own binary is there"
    );
}

#[test]
fn unit_relaunch_starts_the_program_and_reports_a_missing_one() {
    // A harmless program that exits at once with no input: `cmd` on Windows, `true` elsewhere.
    // `/usr/bin/true` exists on both Linux and macOS; macOS has no `/bin/true`.
    let harmless = if cfg!(windows) {
        PathBuf::from(std::env::var_os("ComSpec").unwrap_or_else(|| "cmd.exe".into()))
    } else {
        PathBuf::from("/usr/bin/true")
    };
    let relaunched = Relaunch {
        executable: harmless,
        project: Some(PathBuf::from("project")),
        settings: None,
        test_driver: false,
        replaces: std::process::id(),
    };
    assert!(relaunch(&relaunched).is_ok());
    let missing = Relaunch {
        executable: PathBuf::from("/no/such/orin-binary"),
        ..relaunched
    };
    assert!(relaunch(&missing).is_err());
}

#[test]
fn unit_download_dir_is_the_cache_updates_folder() {
    if let Some(dir) = download_dir() {
        assert!(dir.ends_with("updates"));
    }
}

#[test]
fn regression_a_folder_that_cannot_take_a_new_file_is_found_before_the_download() {
    // Whether Orin's folder could be written to was only found out once the download was complete.
    let folder = tempfile::tempdir().unwrap();
    let missing = folder.path().join("no-such-folder").join("orin");
    let refused = check_replaceable(&missing);
    assert!(
        matches!(refused, Err(UpdateError::Replace { .. })),
        "{refused:?}"
    );
    let there = folder.path().join("orin");
    assert_eq!(check_replaceable(&there), Ok(()));
    let left = std::fs::read_dir(folder.path()).unwrap().count();
    assert_eq!(left, 0, "asking leaves nothing behind");
}
