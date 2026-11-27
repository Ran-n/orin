// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/26 10:09:44.055241
//+ Revised: 	2026/11/26 17:05:49.258895
// -----------------------------------------------------------------------------

//! Counting the lines of a file Git doesn't track yet, from its own text, within a byte budget
//! shared by every new file of one count.

use super::LineChange;
use crate::{Project, ProjectError, files::vanished};
use std::fs::File;
use std::io::{self, BufRead, BufReader, Read};
use std::path::Path;

/// How far into a file Git looks for a NUL byte to call it binary; the same test is used here, so
/// a file in any encoding is counted as Git counts it.
const BINARY_PROBE_BYTES: usize = 8000;

impl Project {
    /// Every line of the new file `relative` counts as added. Only its start is read to tell a
    /// binary file, which takes nothing from `budget`; a text file larger than what `budget` still
    /// allows isn't read, and one that is takes its size from it. `None` when it is gone by now, so
    /// it isn't listed.
    pub(super) fn count_untracked(&self, relative: &Path, budget: &mut u64) -> Option<LineChange> {
        let counted = self.resolve(relative).and_then(|path| {
            File::open(&path)
                .and_then(|file| counted_lines(file, budget))
                .map_err(|error| crate::io_error(&path, error))
        });
        match counted {
            Ok(change) => Some(change),
            Err(error) if vanished(&error) => None,
            Err(error) => Some(not_counted(&error)),
        }
    }
}

/// The lines `file` adds, once its start shows it isn't binary and its size fits in `budget`.
fn counted_lines(mut file: File, budget: &mut u64) -> io::Result<LineChange> {
    let mut start = Vec::with_capacity(BINARY_PROBE_BYTES);
    (&mut file)
        .take(BINARY_PROBE_BYTES as u64)
        .read_to_end(&mut start)?;
    if start.contains(&0) {
        return Ok(LineChange::Binary);
    }
    let size = file.metadata()?.len();
    if size > *budget {
        return Ok(LineChange::Uncounted);
    }
    *budget -= size;
    Ok(match lines_within(&start, file, size)? {
        Some(added) => LineChange::Lines { added, removed: 0 },
        None => LineChange::Binary,
    })
}

/// The lines of `start` and what follows it in `rest`, reading no more than `size` bytes in all: a
/// file growing while it is counted is read only as far as the budget was charged for it.
fn lines_within(start: &[u8], rest: impl Read, size: u64) -> io::Result<Option<usize>> {
    let left = size.saturating_sub(start.len() as u64);
    streamed_lines(start.chain(rest.take(left)))
}

fn not_counted(error: &ProjectError) -> LineChange {
    tracing::warn!(target: "orin::project", %error, "a new file's lines could not be counted");
    LineChange::Uncounted
}

/// The lines in `source`, counted as [`str::lines`] does, or `None` when a NUL byte near its start
/// marks it binary.
fn streamed_lines(source: impl Read) -> io::Result<Option<usize>> {
    let mut reader = BufReader::with_capacity(64 * 1024, source);
    let (mut lines, mut seen, mut last) = (0, 0, b'\n');
    loop {
        let chunk = reader.fill_buf()?;
        let Some(&end) = chunk.last() else {
            break;
        };
        let probed = BINARY_PROBE_BYTES.saturating_sub(seen).min(chunk.len());
        if chunk[..probed].contains(&0) {
            return Ok(None);
        }
        lines += chunk.iter().filter(|&&byte| byte == b'\n').count();
        (seen, last) = (seen + chunk.len(), end);
        let taken = chunk.len();
        reader.consume(taken);
    }
    Ok(Some(lines + usize::from(last != b'\n')))
}

#[cfg(test)]
mod tests {
    use super::{lines_within, streamed_lines};
    use crate::{LINE_COUNT_BUDGET, Project};
    use std::path::Path;

    #[test]
    fn regression_a_new_file_gone_before_its_count_is_left_out() {
        // It was listed as binary.
        let directory = tempfile::TempDir::new().unwrap();
        let project = Project::open(directory.path()).unwrap();
        let mut budget = LINE_COUNT_BUDGET;
        assert_eq!(
            project.count_untracked(Path::new("gone.txt"), &mut budget),
            None
        );
    }

    #[cfg(windows)]
    #[test]
    fn regression_a_new_file_another_program_locks_is_not_counted_rather_than_binary() {
        use super::LineChange;
        use std::os::windows::fs::OpenOptionsExt;
        let directory = tempfile::TempDir::new().unwrap();
        let path = directory.path().join("locked.txt");
        std::fs::write(&path, "text\n").unwrap();
        // Shared with nobody, as a program holding it open for itself does.
        let held = std::fs::OpenOptions::new()
            .read(true)
            .share_mode(0)
            .open(&path)
            .unwrap();
        let project = Project::open(directory.path()).unwrap();
        let mut budget = LINE_COUNT_BUDGET;
        let counted = project.count_untracked(Path::new("locked.txt"), &mut budget);
        drop(held);
        assert_eq!(counted, Some(LineChange::Uncounted));
    }

    #[cfg(unix)]
    #[test]
    fn regression_a_new_file_that_cant_be_read_is_not_counted_rather_than_binary() {
        use super::LineChange;
        use std::os::unix::fs::PermissionsExt;
        let directory = tempfile::TempDir::new().unwrap();
        let path = directory.path().join("locked.txt");
        std::fs::write(&path, "text\n").unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o000)).unwrap();
        let readable = std::fs::File::open(&path).is_ok();
        let project = Project::open(directory.path()).unwrap();
        let mut budget = LINE_COUNT_BUDGET;
        let counted = project.count_untracked(Path::new("locked.txt"), &mut budget);
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600)).unwrap();
        // Root reads it anyway: then it is counted.
        let expected = if readable {
            LineChange::Lines {
                added: 1,
                removed: 0,
            }
        } else {
            LineChange::Uncounted
        };
        assert_eq!(counted, Some(expected));
    }

    #[test]
    fn regression_binary_new_files_take_no_budget_and_still_say_binary() {
        // Each took its whole size from the budget though only its start was read, so the next
        // new files, binary ones too, said "not counted".
        use super::LineChange;
        let directory = tempfile::TempDir::new().unwrap();
        let mut binary = vec![b'a'; 1_000_000];
        binary[0] = 0;
        for name in ["one.png", "two.png"] {
            std::fs::write(directory.path().join(name), &binary).unwrap();
        }
        std::fs::write(directory.path().join("after.txt"), "a\nb\n").unwrap();
        let project = Project::open(directory.path()).unwrap();
        let mut budget = 1_500_000;
        let counted = ["one.png", "two.png", "after.txt"]
            .map(|name| project.count_untracked(Path::new(name), &mut budget));
        let lines = LineChange::Lines {
            added: 2,
            removed: 0,
        };
        let binary = Some(LineChange::Binary);
        assert_eq!(counted, [binary, binary, Some(lines)]);
        assert_eq!(budget, 1_500_000 - 4, "only the text file's bytes count");
    }

    #[test]
    fn regression_a_file_growing_as_it_is_counted_is_read_only_to_its_charged_size() {
        // The rest was read up to 64 MiB, past what the budget was charged for it.
        let grown = &b"b\nc\nd\n"[..];
        assert_eq!(lines_within(b"a\n", grown, 4).unwrap(), Some(2));
    }

    #[test]
    fn unit_streamed_lines_count_as_str_lines_does() {
        for text in ["", "a", "a\n", "a\nb", "a\nb\n", "\n\n", "a\r\nb\r\n"] {
            let streamed = streamed_lines(text.as_bytes()).unwrap();
            assert_eq!(streamed, Some(text.lines().count()), "{text:?}");
        }
    }

    #[test]
    fn unit_a_nul_near_the_start_is_binary_and_one_far_in_is_not() {
        assert_eq!(streamed_lines(&b"a\0b"[..]).unwrap(), None);
        let mut late = vec![b'a'; 9000];
        late.push(0);
        assert_eq!(streamed_lines(&late[..]).unwrap(), Some(1));
    }
}
