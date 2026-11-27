// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/11 17:42:07.279570
//+ Revised: 	2026/11/24 07:47:54.840391
// -----------------------------------------------------------------------------

//! Windows alone: locked files, files waiting to be deleted, and junctions.

#![cfg(windows)]

use orin_project::{DiffChanges, Project, ProjectError};
use std::{fs, path::Path};
use tempfile::TempDir;
#[test]
fn files_locked_by_another_application_report_io_errors() {
    use std::fs::OpenOptions;
    use std::os::windows::fs::OpenOptionsExt;
    let directory = TempDir::new().unwrap();
    let path = directory.path().join("locked");
    fs::write(&path, "text").unwrap();
    let _lock = OpenOptions::new()
        .read(true)
        .share_mode(0)
        .open(&path)
        .unwrap();
    let project = Project::open(directory.path()).unwrap();
    assert!(matches!(
        project.read_file(Path::new("locked")),
        Err(ProjectError::Io { .. })
    ));
}

/// A file deleted while another program holds it open: it stays listed, but can't be opened.
fn deleted_while_open(path: &Path) -> fs::File {
    use std::os::windows::{fs::OpenOptionsExt, io::AsRawHandle};
    use windows_sys::Win32::Storage::FileSystem::{
        DELETE, FILE_DISPOSITION_INFO, FILE_GENERIC_READ, FileDispositionInfo,
        SetFileInformationByHandle,
    };
    let file = fs::OpenOptions::new()
        .access_mode(FILE_GENERIC_READ | DELETE)
        .open(path)
        .unwrap();
    let deleted = FILE_DISPOSITION_INFO { DeleteFile: true };
    // SAFETY: the handle is live and opened for deletion; the structure lives across the call and
    // its size is given.
    let done = unsafe {
        SetFileInformationByHandle(
            file.as_raw_handle(),
            FileDispositionInfo,
            std::ptr::from_ref(&deleted).cast(),
            size_of::<FILE_DISPOSITION_INFO>().try_into().unwrap(),
        )
    };
    assert_ne!(done, 0, "{}", std::io::Error::last_os_error());
    file
}

#[test]
fn regression_a_file_waiting_to_be_deleted_does_not_hide_its_folder() {
    let directory = TempDir::new().unwrap();
    fs::write(directory.path().join("kept.rs"), "text").unwrap();
    let doomed = directory.path().join("doomed.tmp");
    fs::write(&doomed, "text").unwrap();
    let _held = deleted_while_open(&doomed);
    assert!(
        doomed.canonicalize().is_err(),
        "the fixture can't be opened"
    );
    let entries = Project::open(directory.path())
        .unwrap()
        .list_dir(Path::new(""))
        .unwrap();
    let names: Vec<_> = entries.into_iter().map(|entry| entry.name).collect();
    assert_eq!(names, ["kept.rs"]);
}

fn junction(link: &Path, target: &Path) {
    use std::os::windows::process::CommandExt;
    let output = std::process::Command::new("cmd")
        .args(["/C", "mklink", "/J"])
        .arg(link)
        .arg(target)
        .creation_flags(0x0800_0000)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn external_junctions_are_excluded_and_cannot_escape_the_root() {
    let directory = TempDir::new().unwrap();
    let outside = TempDir::new().unwrap();
    fs::write(outside.path().join("secret"), "private").unwrap();
    junction(&directory.path().join("escape"), outside.path());
    let project = Project::open(directory.path()).unwrap();
    assert!(project.list_dir(Path::new("")).unwrap().is_empty());
    assert!(matches!(
        project.list_dir(Path::new("escape")),
        Err(ProjectError::OutsideRoot)
    ));
    assert!(matches!(
        project.read_file(Path::new("escape/secret")),
        Err(ProjectError::OutsideRoot)
    ));
    assert!(matches!(
        project.git_diff(Path::new("escape/missing"), DiffChanges::Unstaged),
        Err(ProjectError::OutsideRoot)
    ));
}

#[test]
fn internal_junctions_keep_alias_paths_in_the_explorer() {
    let directory = TempDir::new().unwrap();
    fs::create_dir(directory.path().join("source")).unwrap();
    fs::write(directory.path().join("source/file"), "text").unwrap();
    junction(
        &directory.path().join("alias"),
        &directory.path().join("source"),
    );
    let project = Project::open(directory.path()).unwrap();
    let file = project.read_file(Path::new("alias/file")).unwrap();
    assert_eq!(file.relative_path, Path::new("alias/file"));
    assert_eq!(
        project.list_dir(Path::new("alias")).unwrap()[0].relative_path,
        file.relative_path
    );
}
