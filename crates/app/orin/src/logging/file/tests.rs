// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/24 04:30:00.133770
//+ Revised: 	2026/11/26 10:09:42.816292
// -----------------------------------------------------------------------------

//! Tests of the log file: rotation while a run writes, so the log never keeps growing unbounded.

use super::*;
use std::fs;

fn previous_of(path: &Path) -> PathBuf {
    let mut old = path.as_os_str().to_owned();
    old.push(".1");
    PathBuf::from(old)
}

#[test]
fn regression_a_log_that_reaches_its_limit_moves_aside_while_the_run_writes() {
    // A session that runs for days used to write one file without limit: rotation only happened at
    // start-up. Now the file moves aside at the limit, and the old one is replaced, so the two
    // together stay at about twice the limit.
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join(LOG_FILE_NAME);
    let mut log = RotatingFile::open(path.clone(), 100).unwrap();
    for _ in 0..4 {
        log.write_all(&[b'a'; 60]).unwrap();
    }
    assert_eq!(fs::metadata(previous_of(&path)).unwrap().len(), 120);
    assert_eq!(fs::metadata(&path).unwrap().len(), 120);
    for _ in 0..2 {
        log.write_all(&[b'b'; 60]).unwrap();
    }
    assert_eq!(fs::metadata(previous_of(&path)).unwrap().len(), 120);
    assert!(fs::metadata(&path).unwrap().len() <= 100 + 60);
    let kept = fs::read(&path).unwrap();
    assert!(
        kept.iter().all(|&byte| byte == b'b'),
        "the newest lines are in the live log"
    );
}

#[test]
fn unit_a_reopened_log_continues_from_its_current_size() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join(LOG_FILE_NAME);
    fs::write(&path, [b'x'; 90]).unwrap();
    let mut log = RotatingFile::open(path.clone(), 100).unwrap();
    log.write_all(&[b'y'; 20]).unwrap();
    assert!(
        !previous_of(&path).exists(),
        "110 bytes isn't rolled until the next write"
    );
    log.write_all(&[b'z'; 5]).unwrap();
    assert_eq!(fs::metadata(previous_of(&path)).unwrap().len(), 90 + 20);
    assert_eq!(fs::read(&path).unwrap(), vec![b'z'; 5]);
}

#[test]
fn regression_a_window_goes_on_in_the_live_log_after_another_moved_it_aside() {
    // Each window counted only its own bytes and kept its file through the other's renames, so its
    // lines went to `orin.log.1`, and after the next roll to a file that was deleted.
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join(LOG_FILE_NAME);
    let mut first = RotatingFile::open(path.clone(), 100).unwrap();
    let mut second = RotatingFile::open(path.clone(), 100).unwrap();
    for _ in 0..5 {
        first.write_all(&[b'a'; 60]).unwrap();
    }
    second.write_all(&[b'b'; 30]).unwrap();
    let live = fs::read(&path).unwrap();
    assert_eq!(live, [[b'a'; 60].as_slice(), &[b'b'; 30]].concat());
    assert_eq!(fs::metadata(previous_of(&path)).unwrap().len(), 120);
}

#[test]
fn regression_windows_sharing_a_log_count_its_bytes_together() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join(LOG_FILE_NAME);
    let mut first = RotatingFile::open(path.clone(), 100).unwrap();
    let mut second = RotatingFile::open(path.clone(), 100).unwrap();
    first.write_all(&[b'a'; 60]).unwrap();
    second.write_all(&[b'b'; 60]).unwrap();
    first.write_all(&[b'c'; 60]).unwrap();
    assert_eq!(fs::metadata(previous_of(&path)).unwrap().len(), 120);
    assert_eq!(fs::read(&path).unwrap(), vec![b'c'; 60]);
}

#[test]
fn unit_a_full_log_that_cannot_be_moved_aside_goes_on_and_is_tried_again_later() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join(LOG_FILE_NAME);
    // A folder in the old log's place: no file is ever renamed over it.
    fs::create_dir(previous_of(&path)).unwrap();
    let mut log = RotatingFile::open(path.clone(), 100).unwrap();
    // Lines of 60 bytes, as the log's events end with a line break.
    let line = |letter: &str| format!("{}\n", letter.repeat(59));
    for _ in 0..3 {
        log.write_all(line("a").as_bytes()).unwrap();
    }
    let grown = fs::read_to_string(&path).unwrap();
    let kept = grown.lines().filter(|kept| *kept == "a".repeat(59)).count();
    assert_eq!(kept, 3, "nothing is lost");
    // It was said only on a console nobody has: the release build has none.
    let note = grown
        .lines()
        .find(|kept| kept.contains("could not be moved aside"));
    let note: serde_json::Value = serde_json::from_str(note.expect(&grown)).unwrap();
    for key in ["timestamp", "threadName", "level", "target"] {
        assert!(note.get(key).is_some(), "the note has no {key}: {note}");
    }
    fs::remove_dir(previous_of(&path)).unwrap();
    for _ in 0..2 {
        log.write_all(line("b").as_bytes()).unwrap();
    }
    // Tried again once grown by the limit: the a lines and the note went aside, the b ones go on.
    let moved = fs::read_to_string(previous_of(&path)).unwrap();
    assert!(moved.starts_with(&line("a").repeat(3)), "{moved}");
    let live = fs::read_to_string(&path).unwrap();
    assert!(
        !live.is_empty() && live.lines().all(|kept| kept == "b".repeat(59)),
        "{live}"
    );
}
