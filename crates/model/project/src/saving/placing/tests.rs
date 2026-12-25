// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/26 06:01:28.260202
//+ Revised: 	2026/11/26 06:01:28.260202
// -----------------------------------------------------------------------------

//! A replacement the system stops half way through still leaves the new text in place.

use super::*;
use std::io::Write;

fn path_of(wide: &[u16]) -> std::path::PathBuf {
    String::from_utf16(&wide[..wide.len() - 1]).unwrap().into()
}

fn staged(directory: &Path, text: &str) -> NamedTempFile {
    let mut temporary = NamedTempFile::new_in(directory).unwrap();
    temporary.write_all(text.as_bytes()).unwrap();
    temporary
}

#[test]
fn regression_a_replace_that_removes_the_document_and_stops_keeps_the_new_text() {
    // ReplaceFileW can delete the document and fail with 1176, and the staged file went with it.
    let directory = tempfile::tempdir().unwrap();
    let document = directory.path().join("main.rs");
    fs::write(&document, "old").unwrap();
    let half_way = |destination: &[u16], _: &[u16]| {
        fs::remove_file(path_of(destination)).unwrap();
        Err(io::Error::from_raw_os_error(1176))
    };
    persist_with(staged(directory.path(), "new"), &document, half_way)
        .unwrap()
        .unwrap();
    assert_eq!(fs::read_to_string(&document).unwrap(), "new");
    assert_eq!(
        fs::read_dir(directory.path()).unwrap().count(),
        1,
        "no staged file is left over"
    );
}

#[test]
fn regression_a_replace_that_moves_the_document_aside_and_stops_keeps_the_new_text() {
    let directory = tempfile::tempdir().unwrap();
    let document = directory.path().join("main.rs");
    fs::write(&document, "old").unwrap();
    let aside = directory.path().join("main.rs.aside");
    let half_way = |destination: &[u16], _: &[u16]| {
        fs::rename(path_of(destination), &aside).unwrap();
        Err(io::Error::from_raw_os_error(1177))
    };
    persist_with(staged(directory.path(), "new"), &document, half_way)
        .unwrap()
        .unwrap();
    assert_eq!(fs::read_to_string(&document).unwrap(), "new");
}

#[test]
fn regression_a_replace_stopped_by_another_reader_is_tried_again() {
    // Undoing an agent's change failed on a busy machine, with both files left as they were.
    let directory = tempfile::tempdir().unwrap();
    let document = directory.path().join("main.rs");
    fs::write(&document, "old").unwrap();
    let calls = std::cell::Cell::new(0);
    let held_once = |destination: &[u16], source: &[u16]| {
        calls.set(calls.get() + 1);
        match calls.get() {
            1 => Err(io::Error::from_raw_os_error(1175)),
            _ => replace_file_once(destination, source),
        }
    };
    persist_with(staged(directory.path(), "new"), &document, held_once)
        .unwrap()
        .unwrap();
    assert_eq!(calls.get(), 2);
    assert_eq!(fs::read_to_string(&document).unwrap(), "new");
}

#[test]
fn unit_a_refused_replace_is_an_error_and_leaves_the_document() {
    let directory = tempfile::tempdir().unwrap();
    let document = directory.path().join("main.rs");
    fs::write(&document, "old").unwrap();
    let refused = |_: &[u16], _: &[u16]| Err(io::Error::from_raw_os_error(2));
    assert!(persist_with(staged(directory.path(), "new"), &document, refused).is_err());
    assert_eq!(fs::read_to_string(&document).unwrap(), "old");
}
