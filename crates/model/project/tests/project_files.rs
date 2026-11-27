// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/11 15:12:37.137197
//+ Revised: 	2026/11/26 06:49:01.338324
// -----------------------------------------------------------------------------

//! Reading, listing and confining paths to the project folder.

use std::fs;

use orin_project::{ByteOrderMark, DiffChanges, MAX_FILE_BYTES, Project, ProjectError};
use std::path::Path;
use tempfile::TempDir;

#[path = "project_files/paths.rs"]
mod paths;

#[test]
fn directory_cannot_be_read_as_a_text_document() {
    let directory = TempDir::new().unwrap();
    let project = Project::open(directory.path()).unwrap();
    assert!(matches!(
        project.read_file(Path::new("")),
        Err(ProjectError::Io { .. })
    ));
}

#[test]
fn unit_an_entry_is_contained_while_it_is_on_disk() {
    let directory = TempDir::new().unwrap();
    std::fs::write(directory.path().join("here.rs"), "").unwrap();
    let project = Project::open(directory.path()).unwrap();
    assert!(project.contains_entry(Path::new("here.rs")));
    assert!(!project.contains_entry(Path::new("gone.rs")));
}

#[test]
fn regression_a_folder_read_as_a_file_says_it_is_a_folder() {
    // A link to a folder said the file couldn't be read: "access denied" on Windows.
    let directory = TempDir::new().unwrap();
    std::fs::create_dir(directory.path().join("tests")).unwrap();
    let project = Project::open(directory.path()).unwrap();
    let Err(ProjectError::Io { source, .. }) = project.read_file(Path::new("tests")) else {
        panic!("a folder is no text file");
    };
    assert_eq!(source.kind(), std::io::ErrorKind::IsADirectory);
}

#[cfg(unix)]
#[test]
fn regression_fifo_is_rejected_without_waiting_for_a_writer() {
    // File::open on a FIFO used to block a worker indefinitely, including at shutdown.
    use std::{os::unix::fs::OpenOptionsExt, sync::mpsc, time::Duration};
    let directory = TempDir::new().unwrap();
    let path = directory.path().join("pipe");
    assert!(
        std::process::Command::new("mkfifo")
            .arg(&path)
            .status()
            .unwrap()
            .success()
    );
    let project = Project::open(directory.path()).unwrap();
    let (sender, receiver) = mpsc::channel();
    let reader =
        std::thread::spawn(move || sender.send(project.read_file(Path::new("pipe"))).unwrap());
    let first = receiver.recv_timeout(Duration::from_secs(2));
    let prompt = first.is_ok();
    let result = match first {
        Ok(result) => result,
        Err(_) => {
            // Unblock the old implementation too, so a failing regression leaves no thread.
            drop(
                fs::OpenOptions::new()
                    .read(true)
                    .write(true)
                    .custom_flags(libc::O_NONBLOCK)
                    .open(&path)
                    .unwrap(),
            );
            receiver.recv_timeout(Duration::from_secs(5)).unwrap()
        }
    };
    reader.join().unwrap();
    assert!(prompt, "opening a FIFO waited for a writer");
    assert!(matches!(result, Err(ProjectError::Io { .. })));
}

#[test]
fn reads_unicode_text_preserving_bytes_and_relative_paths() {
    let directory = TempDir::new().unwrap();
    fs::create_dir(directory.path().join("niño")).unwrap();
    let text = "Orixe e intelixencia 🌱\r\n";
    fs::write(directory.path().join("niño/árbore.rs"), text).unwrap();
    let project = Project::open(directory.path()).unwrap();
    let file = project.read_file(Path::new("./niño/árbore.rs")).unwrap();
    assert_eq!(file.text, text);
    assert_eq!(file.byte_len, text.len());
    assert_eq!(file.relative_path, Path::new("niño/árbore.rs"));
    assert_eq!(
        project.list_dir(Path::new("niño")).unwrap()[0].relative_path,
        file.relative_path
    );
}

#[test]
fn reports_missing_files_and_non_directory_roots() {
    let directory = TempDir::new().unwrap();
    let project = Project::open(directory.path()).unwrap();
    assert!(matches!(
        project.read_file(Path::new("missing")),
        Err(ProjectError::Io { .. })
    ));
    assert!(matches!(
        Project::open(&directory.path().join("missing")),
        Err(ProjectError::Io { .. })
    ));
    fs::write(directory.path().join("file"), "text").unwrap();
    assert!(matches!(
        Project::open(&directory.path().join("file")),
        Err(ProjectError::NotDirectory)
    ));
    assert!(matches!(
        project.list_dir(Path::new("file")),
        Err(ProjectError::Io { .. })
    ));
}

#[test]
fn rejects_binary_non_utf8_and_oversized_files() {
    let directory = TempDir::new().unwrap();
    let project = Project::open(directory.path()).unwrap();
    for (name, content) in [
        ("binary", vec![0, 65]),
        ("encoding", vec![255]),
        ("large", vec![65; MAX_FILE_BYTES + 1]),
    ] {
        fs::write(directory.path().join(name), content).unwrap();
    }
    assert!(matches!(
        project.read_file(Path::new("binary")),
        Err(ProjectError::Binary)
    ));
    assert!(matches!(
        project.read_file(Path::new("encoding")),
        Err(ProjectError::Encoding)
    ));
    assert!(matches!(
        project.read_file(Path::new("large")),
        Err(ProjectError::TooLarge)
    ));
    fs::write(directory.path().join("boundary"), vec![65; MAX_FILE_BYTES]).unwrap();
    assert_eq!(
        project.read_file(Path::new("boundary")).unwrap().byte_len,
        MAX_FILE_BYTES
    );
}

proptest::proptest! {
    #![proptest_config(proptest::test_runner::Config::with_cases(48))]
    #[test]
    fn text_files_round_trip_without_modification(text in "\u{feff}?[^\\x00]{0,256}") {
        let directory = TempDir::new().unwrap();
        fs::write(directory.path().join("text"), &text).unwrap();
        let file = Project::open(directory.path()).unwrap().read_file(Path::new("text")).unwrap();
        proptest::prop_assert_eq!(file.byte_len, text.len());
        let mark = if file.mark == ByteOrderMark::Present { "\u{feff}" } else { "" };
        proptest::prop_assert_eq!(format!("{mark}{}", file.text), text);
    }

    #[test]
    fn parent_components_are_never_resolved(name in "[a-z]{1,16}") {
        let directory = TempDir::new().unwrap();
        let project = Project::open(directory.path()).unwrap();
        let path = format!("{name}/../file");
        proptest::prop_assert!(matches!(project.read_file(Path::new(&path)), Err(ProjectError::InvalidPath)));
    }
}
