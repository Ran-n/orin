// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/25 13:58:29.886371
//+ Revised: 	2026/11/25 19:50:53.350096
// -----------------------------------------------------------------------------

//! A save on Unix keeps what renaming a new file over the old one would lose: its other names, its
//! owner and its group; and it never replaces a file the person may not write.

use super::fixture;
use orin_project::ProjectError;
use std::{
    fs,
    io::ErrorKind,
    os::unix::fs::{MetadataExt, PermissionsExt, chown},
    path::Path,
    process::Command,
};

/// What `id` answers with `argument`, as numbers.
fn id(argument: &str) -> Vec<u32> {
    let output = Command::new("id").arg(argument).output().unwrap();
    let text = String::from_utf8(output.stdout).unwrap();
    text.split_whitespace()
        .map(|number| number.parse().unwrap())
        .collect()
}

#[test]
fn regression_a_save_reaches_every_name_of_a_hard_linked_file() {
    // The new file took one name; the other kept the old text.
    let (directory, project) = fixture();
    let other = directory.path().join("other.rs");
    fs::hard_link(directory.path().join("file.rs"), &other).unwrap();
    let mut document = project.read_file(Path::new("file.rs")).unwrap();
    for text in ["much longer than before\n", "short\n"] {
        document = project.save_file(&document, text).unwrap();
        assert_eq!(fs::read_to_string(&other).unwrap(), text);
    }
    assert_eq!(document, project.read_file(Path::new("file.rs")).unwrap());
    assert_eq!(fs::read_dir(directory.path()).unwrap().count(), 2);
}

#[test]
fn unit_a_hard_linked_file_changed_on_disk_is_not_overwritten() {
    let (directory, project) = fixture();
    let path = directory.path().join("file.rs");
    fs::hard_link(&path, directory.path().join("other.rs")).unwrap();
    let document = project.read_file(Path::new("file.rs")).unwrap();
    fs::write(&path, "written elsewhere").unwrap();
    assert!(matches!(
        project.save_file(&document, "mine"),
        Err(ProjectError::Conflict)
    ));
    assert_eq!(fs::read_to_string(&path).unwrap(), "written elsewhere");
}

#[test]
fn regression_a_save_keeps_the_files_group() {
    // The new file got the saver's own group, so the file's group lost its access.
    let (directory, project) = fixture();
    let path = directory.path().join("file.rs");
    let own = fs::metadata(&path).unwrap().gid();
    let Some(group) = id("-G").into_iter().find(|&group| group != own) else {
        // Someone in a single group can give a file to no other.
        return;
    };
    chown(&path, None, Some(group)).unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o664)).unwrap();
    let document = project.read_file(Path::new("file.rs")).unwrap();
    project.save_file(&document, "manual").unwrap();
    let saved = fs::metadata(&path).unwrap();
    assert_eq!((saved.gid(), saved.mode() & 0o777), (group, 0o664));
}

#[test]
fn regression_a_file_the_person_cant_write_is_not_replaced() {
    // Any write bit was enough, even one for somebody else.
    if id("-u") == [0] {
        // Root may write every file.
        return;
    }
    let (directory, project) = fixture();
    let path = directory.path().join("file.rs");
    fs::set_permissions(&path, fs::Permissions::from_mode(0o446)).unwrap();
    let document = project.read_file(Path::new("file.rs")).unwrap();
    let refused = project.save_file(&document, "manual");
    assert!(
        matches!(&refused, Err(ProjectError::Io { source, .. }) if source.kind() == ErrorKind::PermissionDenied),
        "{refused:?}"
    );
    assert_eq!(fs::read_to_string(&path).unwrap(), document.text);
    assert_eq!(fs::read_dir(directory.path()).unwrap().count(), 1);
}
