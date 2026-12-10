/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/10 00:31:43.317669
+ Revised: 	2026/12/10 08:12:54.479886
*/

//! Deleting a session's image folder: the folders above it that go with it, what stays when another
//! session's images are still there, and a folder that won't go is left for the next start.

use super::*;
#[cfg(windows)]
use crate::process_folders::sweep_in;
use std::fs;
#[cfg(windows)]
use std::path::Path;

/// Make `path` a file that Windows won't delete while the returned handle is open.
#[cfg(windows)]
fn held_open(path: &Path) -> fs::File {
    use std::os::windows::fs::OpenOptionsExt;
    fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .share_mode(0)
        .open(path)
        .unwrap()
}

#[test]
fn unit_only_a_folder_in_use_or_already_gone_is_left_for_later() {
    assert!(is_left_for_later(&io::Error::from(
        io::ErrorKind::DirectoryNotEmpty
    )));
    assert!(is_left_for_later(&io::Error::from(io::ErrorKind::NotFound)));
    assert!(!is_left_for_later(&io::Error::from(
        io::ErrorKind::PermissionDenied
    )));
}

#[test]
fn unit_a_session_folder_goes_but_a_parent_holding_other_images_stays() {
    let temp = tempfile::tempdir().unwrap();
    let images = temp.path().join("images");
    let session = images.join("1");
    let other = images.join("2");
    fs::create_dir_all(&session).unwrap();
    fs::create_dir_all(&other).unwrap();
    fs::write(session.join("1.png"), b"first").unwrap();
    fs::write(other.join("2.png"), b"second").unwrap();
    let folder = ImageFolder {
        folder: session.clone(),
        parents: vec![images.clone(), temp.path().to_owned()],
    };
    folder.remove();
    assert!(!session.exists(), "the session's own folder goes");
    assert_eq!(fs::read(other.join("2.png")).unwrap(), b"second");
    assert!(images.is_dir(), "another session's images keep it");
}

#[test]
fn unit_a_parent_that_is_not_a_folder_is_left_alone() {
    let temp = tempfile::tempdir().unwrap();
    let session = temp.path().join("1");
    fs::create_dir_all(&session).unwrap();
    let blocker = temp.path().join("not-a-folder");
    fs::write(&blocker, b"kept").unwrap();
    let folder = ImageFolder {
        folder: session.clone(),
        parents: vec![blocker.clone()],
    };
    folder.remove();
    assert!(!session.exists());
    assert_eq!(fs::read(&blocker).unwrap(), b"kept");
}

#[cfg(windows)]
#[test]
fn regression_a_session_folder_that_cannot_be_deleted_is_kept_for_the_quit_to_clear() {
    let temp = tempfile::tempdir().unwrap();
    let session = temp.path().join("1");
    fs::create_dir(&session).unwrap();
    let _held = held_open(&session.join("1.png"));
    let folder = ImageFolder {
        folder: session.clone(),
        parents: Vec::new(),
    };
    folder.remove();
    assert!(session.join("1.png").exists(), "still there, and logged");
}

#[cfg(windows)]
#[test]
fn regression_a_dead_processs_folder_that_cannot_be_deleted_is_counted_out_and_kept() {
    let temp = tempfile::tempdir().unwrap();
    let dead = temp.path().join("orin-4242");
    fs::create_dir(&dead).unwrap();
    let _held = held_open(&dead.join("held.png"));
    let removed = sweep_in(temp.path(), |_| false, KIND).unwrap();
    assert_eq!(removed, 0);
    assert!(dead.is_dir());
}

#[test]
fn regression_a_closing_session_does_not_fail_another_s_first_image() {
    // A session closing removed the shared images folder just after a new session had made it,
    // so that session's folder couldn't be made and its image stayed in memory.
    let base = tempfile::tempdir().unwrap();
    let images = base.path().join("images");
    let closing = ImageFolder {
        folder: images.join("closing"),
        parents: vec![images.clone()],
    };
    let stop = std::sync::atomic::AtomicBool::new(false);
    std::thread::scope(|scope| {
        scope.spawn(|| {
            while !stop.load(Ordering::Relaxed) {
                closing.remove();
            }
        });
        for session in 0..2000 {
            let opening = ImageFolder {
                folder: images.join(session.to_string()),
                parents: vec![images.clone()],
            };
            let made = opening.create();
            let _ = fs::remove_dir(opening.path());
            if let Err(error) = made {
                stop.store(true, Ordering::Relaxed);
                panic!("session {session}'s folder wasn't made: {error}");
            }
        }
        stop.store(true, Ordering::Relaxed);
    });
}
