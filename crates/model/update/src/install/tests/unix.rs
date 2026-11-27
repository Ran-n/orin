// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/25 13:56:40.964242
//+ Revised: 	2026/11/25 19:51:00.371082
// -----------------------------------------------------------------------------

//! Tests of what differs on Linux and macOS: starts through a symlink, and the terminal's group.

use super::*;
use std::{
    fs,
    os::unix::fs::{PermissionsExt, symlink},
};

/// Update an Orin in `folder/real` that was started through `folder/links/orin`, a link to `target`.
/// Returns the executable that start names.
fn update_started_through(folder: &Path, target: &Path) -> PathBuf {
    let real = folder.join("real");
    fs::create_dir(&real).unwrap();
    fs::create_dir(folder.join("links")).unwrap();
    fs::write(real.join("orin"), "old").unwrap();
    fs::write(folder.join("download"), "new").unwrap();
    let link = folder.join("links").join("orin");
    symlink(target, &link).unwrap();
    let executable = still_there(link).unwrap();
    swap::swap(&folder.join("download"), &executable, |new| {
        let backups = fs::read_dir(&real).unwrap().count() - 1;
        assert_eq!(backups, 1, "the backup is beside the program, not the link");
        replace::replace(new, &executable)
    })
    .unwrap();
    executable
}

fn assert_replaced_behind_its_link(folder: &Path, executable: &Path) {
    let program = folder.canonicalize().unwrap().join("real").join("orin");
    assert_eq!(executable, program);
    assert_eq!(fs::read_to_string(&program).unwrap(), "new");
    let link = folder.join("links").join("orin");
    assert!(fs::symlink_metadata(&link).unwrap().is_symlink());
    assert_eq!(fs::read_dir(folder.join("links")).unwrap().count(), 1);
}

#[test]
fn regression_an_update_started_through_a_link_replaces_the_program_itself() {
    // macOS names the link Orin was started by, and the backup was made beside it, in a folder the
    // user often may not write to.
    let folder = tempfile::tempdir().unwrap();
    let target = folder.path().join("real").join("orin");
    let executable = update_started_through(folder.path(), &target);
    assert_replaced_behind_its_link(folder.path(), &executable);
}

#[test]
fn regression_a_relative_link_is_read_from_the_links_own_folder() {
    // The relative target was read from the current folder instead, where there is no program.
    let folder = tempfile::tempdir().unwrap();
    let executable = update_started_through(folder.path(), Path::new("../real/orin"));
    assert_replaced_behind_its_link(folder.path(), &executable);
}

/// A program that runs until its input ends. Another process writes it: a file this one had open for
/// writing could still be held by a child of another test, and then can't be started.
fn waiting_program(folder: &Path) -> PathBuf {
    let program = folder.join("orin");
    let script = r#"printf '#!/bin/sh\nread -r line\n' > "$1" && chmod 755 "$1""#;
    let written = Command::new("sh")
        .args(["-c", script, "sh"])
        .arg(&program)
        .status()
        .unwrap();
    assert!(written.success());
    program
}

#[test]
fn regression_a_restarted_orin_leaves_the_terminals_foreground_group() {
    // It stayed in the group of the Orin it replaced, so a terminal that closed with that one sent
    // SIGHUP to the new one too.
    let folder = tempfile::tempdir().unwrap();
    let relaunch = Relaunch {
        executable: waiting_program(folder.path()),
        ..restart()
    };
    let mut child = detached(&relaunch).stdin(Stdio::piped()).spawn().unwrap();
    let id = child.id().to_string();
    let listed = Command::new("ps")
        .args(["-o", "pgid=", "-p", &id])
        .output()
        .unwrap();
    drop(child.stdin.take());
    child.wait().unwrap();
    assert_eq!(String::from_utf8_lossy(&listed.stdout).trim(), id);
}

#[test]
fn regression_a_read_only_folder_refuses_the_update_before_the_download() {
    // A mounted disk image and a folder of another user took the whole download first.
    if is_root() {
        // Root may write in any folder, so none can be refused.
        return;
    }
    let folder = tempfile::tempdir().unwrap();
    fs::set_permissions(folder.path(), fs::Permissions::from_mode(0o555)).unwrap();
    let refused = check_replaceable(&folder.path().join("orin"));
    fs::set_permissions(folder.path(), fs::Permissions::from_mode(0o755)).unwrap();
    assert!(
        matches!(refused, Err(UpdateError::Replace { .. })),
        "{refused:?}"
    );
}

fn is_root() -> bool {
    let answer = Command::new("id").arg("-u").output().unwrap();
    String::from_utf8_lossy(&answer.stdout).trim() == "0"
}
