/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/11 22:51:38.450960
+ Revised: 	2026/12/25 11:47:00.545449
*/

//! Bounded retries for transient Windows file-sharing conflicts.
//!
//! Replacing a file that another handle (a reader, an agent, an antivirus scan) has open fails on
//! Windows with "Access is denied" or a sharing violation until that handle closes, usually within
//! milliseconds. Other platforms never report these errors for that reason, so they never retry.

use std::{io, path::Path, thread, time::Duration};
use tempfile::NamedTempFile;

const ATTEMPTS: u32 = 8;
const MAX_DELAY: Duration = Duration::from_millis(50);

/// Run `operation`, retrying it with a short backoff (at most about 0.3 s in total) while it fails with
/// a Windows sharing conflict. Any other error, or the last conflict, is returned unchanged.
pub fn retry<T>(mut operation: impl FnMut() -> io::Result<T>) -> io::Result<T> {
    let mut attempt = 1;
    loop {
        match operation() {
            Err(error) if attempt < ATTEMPTS && is_sharing_conflict(&error) => {
                tracing::debug!(target: "orin::sharing", attempt, %error, "file busy; retrying");
                thread::sleep(delay(attempt));
                attempt += 1;
            }
            result => return result,
        }
    }
}

/// Put the complete `temporary` file in the place of `path`, which another program may have open. If
/// every attempt fails, the temporary file is deleted and `path` is as it was.
pub fn persist(temporary: NamedTempFile, path: &Path) -> io::Result<()> {
    // Each failed attempt hands the temporary file back.
    let mut pending = Some(temporary);
    retry(|| {
        let file = pending.take().ok_or(io::ErrorKind::NotFound)?;
        file.persist(path).map(drop).map_err(|error| {
            pending = Some(error.file);
            error.error
        })
    })
}

fn delay(attempt: u32) -> Duration {
    Duration::from_millis(5u64 << attempt.min(4)).min(MAX_DELAY)
}

fn is_sharing_conflict(error: &io::Error) -> bool {
    // ERROR_ACCESS_DENIED (5), ERROR_SHARING_VIOLATION (32), ERROR_LOCK_VIOLATION (33), and what
    // ReplaceFileW says when a file it had open was opened again under it, leaving both as they
    // were: ERROR_UNABLE_TO_REMOVE_REPLACED (1175).
    cfg!(windows) && matches!(error.raw_os_error(), Some(5 | 32 | 33 | 1175))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn denied() -> io::Error {
        io::Error::from_raw_os_error(5)
    }

    #[test]
    fn unit_success_runs_once() {
        let mut calls = 0;
        assert_eq!(
            retry(|| {
                calls += 1;
                Ok(7)
            })
            .unwrap(),
            7
        );
        assert_eq!(calls, 1);
    }

    #[test]
    fn unit_unrelated_errors_are_returned_without_retrying() {
        let mut calls = 0;
        let error = retry::<()>(|| {
            calls += 1;
            Err(io::ErrorKind::NotFound.into())
        })
        .unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::NotFound);
        assert_eq!(calls, 1);
    }

    #[cfg(windows)]
    #[test]
    fn unit_transient_conflict_recovers() {
        let mut calls = 0;
        let value = retry(|| {
            calls += 1;
            if calls < 3 {
                Err(denied())
            } else {
                Ok("saved")
            }
        })
        .unwrap();
        assert_eq!((value, calls), ("saved", 3));
    }

    /// A file with `old` in it, and its replacement.
    #[cfg(windows)]
    fn old_and_new(folder: &Path) -> (std::path::PathBuf, NamedTempFile) {
        let path = folder.join("kept.json");
        std::fs::write(&path, "old").unwrap();
        let temporary = NamedTempFile::new_in(folder).unwrap();
        std::fs::write(temporary.path(), "new").unwrap();
        (path, temporary)
    }

    /// `path` open as a program that lets nobody replace it meanwhile has it.
    #[cfg(windows)]
    fn held(path: &Path) -> std::fs::File {
        use std::os::windows::fs::OpenOptionsExt;
        const FILE_SHARE_READ: u32 = 1;
        let mut options = std::fs::OpenOptions::new();
        let options = options.read(true).share_mode(FILE_SHARE_READ);
        options.open(path).unwrap()
    }

    #[cfg(windows)]
    #[test]
    fn regression_a_file_open_for_a_moment_is_replaced_once_it_is_closed() {
        let folder = tempfile::tempdir().unwrap();
        let (path, temporary) = old_and_new(folder.path());
        let reader = held(&path);
        let closing = thread::spawn(move || {
            thread::sleep(Duration::from_millis(30));
            drop(reader);
        });
        persist(temporary, &path).unwrap();
        closing.join().unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "new");
    }

    #[cfg(windows)]
    #[test]
    fn unit_a_file_that_stays_open_is_left_as_it_was() {
        let folder = tempfile::tempdir().unwrap();
        let (path, temporary) = old_and_new(folder.path());
        let reader = held(&path);
        persist(temporary, &path).unwrap_err();
        drop(reader);
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "old");
        let left = std::fs::read_dir(folder.path()).unwrap().count();
        assert_eq!(left, 1, "the temporary file is gone");
    }

    #[cfg(windows)]
    #[test]
    fn unit_persistent_conflict_stops_after_bounded_attempts() {
        let mut calls = 0;
        let error = retry::<()>(|| {
            calls += 1;
            Err(denied())
        })
        .unwrap_err();
        assert_eq!(error.raw_os_error(), Some(5));
        assert_eq!(calls, ATTEMPTS);
    }

    #[cfg(unix)]
    #[test]
    fn unit_unix_never_retries_permission_errors() {
        let mut calls = 0;
        assert!(
            retry::<()>(|| {
                calls += 1;
                Err(denied())
            })
            .is_err()
        );
        assert_eq!(calls, 1);
    }

    #[test]
    fn unit_backoff_is_capped() {
        let total: Duration = (1..ATTEMPTS).map(delay).sum();
        assert!(total <= Duration::from_millis(300), "{total:?}");
        assert!((1..ATTEMPTS).all(|attempt| delay(attempt) <= MAX_DELAY));
    }
}
