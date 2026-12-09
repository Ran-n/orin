/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/30 23:10:24.639177
+ Revised: 	2026/12/02 16:35:24.146523
*/

//! Sessions' image folders are made private, deleted when their session stops, and the folders
//! a crashed Orin left are found and deleted at the next start, never a running one's.

use super::*;

const PNG: &[u8] = b"\x89PNG\r\n\x1a\nimage";

fn png() -> ImageAttachment {
    ImageAttachment::new("shot.png", PNG.to_vec()).unwrap()
}

#[test]
fn unit_a_process_folder_is_named_by_its_process() {
    let temp = Path::new("temp");
    assert_eq!(process_folder_in(temp, 42), temp.join("orin-42"));
    assert_eq!(process_of("orin-42"), Some(42));
    for other in [
        "orin-",
        "orin-project",
        "orin-4x",
        "orin-99999999999",
        "zed-42",
        "orin--1",
    ] {
        assert_eq!(process_of(other), None, "{other}");
    }
    assert!(process_folder().ends_with(format!("orin-{}", std::process::id())));
}

#[test]
fn integration_sent_images_are_numbered_files_in_the_session_folder() {
    let temp = tempfile::tempdir().unwrap();
    let folder = temp.path().join("images").join("1");
    let mut store = SessionImages::new(ImageFolder::at(folder.clone()));
    let mut images = vec![png(), png()];
    images[1].mime = "image/jpeg".into();
    store.keep(&mut images);
    assert_eq!(images[0].stored, Some(folder.join("1.png")));
    assert_eq!(images[1].stored, Some(folder.join("2.jpg")));
    assert_eq!(std::fs::read(folder.join("1.png")).unwrap(), PNG);
    let mut later = vec![png()];
    store.keep(&mut later);
    assert_eq!(later[0].stored, Some(folder.join("3.png")), "numbers go on");
}

#[cfg(unix)]
#[test]
fn integration_a_session_folder_is_readable_by_its_user_only() {
    use std::os::unix::fs::PermissionsExt;
    let temp = tempfile::tempdir().unwrap();
    let folder = temp.path().join("orin-1").join("images").join("1");
    SessionImages::new(ImageFolder::at(folder.clone())).keep(&mut [png()]);
    for made in [&folder, &temp.path().join("orin-1")] {
        let mode = std::fs::metadata(made).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o700, "{}", made.display());
    }
}

#[test]
fn integration_a_stopped_session_leaves_no_folder_and_empty_parents_go_with_it() {
    let temp = tempfile::tempdir().unwrap();
    let process = temp.path().join("orin-7");
    let images = process.join("images");
    let folder = |number: &str| ImageFolder {
        folder: images.join(number),
        parents: vec![images.clone(), process.clone()],
    };
    let (first, second) = (folder("1"), folder("2"));
    SessionImages::new(first.clone()).keep(&mut [png()]);
    SessionImages::new(second.clone()).keep(&mut [png()]);
    first.remove();
    assert!(!first.path().exists());
    assert!(
        second.path().join("1.png").exists(),
        "another session's images stay"
    );
    second.remove();
    assert!(
        !process.exists(),
        "the last session takes the empty folders with it"
    );
    second.remove();
}

#[test]
fn integration_the_sweep_deletes_only_the_folders_of_ended_processes() {
    let temp = tempfile::tempdir().unwrap();
    for name in ["orin-10", "orin-11", "orin-project"] {
        let images = temp.path().join(name).join("images").join("1");
        std::fs::create_dir_all(&images).unwrap();
        std::fs::write(images.join("1.png"), PNG).unwrap();
    }
    // A file of that name is not a process's folder.
    std::fs::write(temp.path().join("orin-12"), b"").unwrap();
    let removed = sweep_leftovers_in(temp.path(), |process| process == 11).unwrap();
    assert_eq!(removed, 1);
    assert!(
        !temp.path().join("orin-10").exists(),
        "an ended Orin's folder goes"
    );
    assert!(
        temp.path().join("orin-11").exists(),
        "a running Orin's folder stays"
    );
    assert!(
        temp.path().join("orin-project").exists(),
        "other folders stay"
    );
    assert!(temp.path().join("orin-12").exists());
}

#[test]
fn integration_this_process_counts_as_running_and_an_ended_one_does_not() {
    assert!(is_running(std::process::id()));
    let mut child = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--list", "no-such-test"])
        .stdout(std::process::Stdio::null())
        .spawn()
        .unwrap();
    let id = child.id();
    child.wait().unwrap();
    assert!(!is_running(id));
}

#[test]
fn unit_the_sweep_of_a_missing_folder_says_why() {
    let temp = tempfile::tempdir().unwrap();
    let error = sweep_leftovers_in(&temp.path().join("gone"), |_| false).unwrap_err();
    assert_eq!(error.kind(), io::ErrorKind::NotFound);
}

#[test]
fn unit_removing_a_folder_already_gone_is_no_error() {
    let temp = tempfile::tempdir().unwrap();
    remove_folder(&temp.path().join("gone")).unwrap();
}
