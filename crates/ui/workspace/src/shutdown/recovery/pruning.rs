// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/24 04:58:44.572904
//+ Revised: 	2026/11/26 15:30:46.515491
// -----------------------------------------------------------------------------

//! Listing the recovery copies, the start-up notice about new ones, and pruning. Dismissing the
//! notice remembers the newest copy and then prunes; nothing is pruned before that.

use super::write_atomic;
use std::{
    fs,
    io::ErrorKind,
    path::{Path, PathBuf},
    time::{Duration, SystemTime},
};

/// The most copies kept once the notice is dismissed; the newest are kept.
pub const MAX_COPIES: usize = 10;
/// The age after which a copy is pruned once the notice is dismissed.
pub const MAX_AGE: Duration = Duration::from_secs(30 * 24 * 60 * 60);
/// The file that names every copy the notice was dismissed for, one per line.
const SEEN: &str = "seen";
/// What an earlier Orin kept instead: the newest copy the notice was dismissed for.
const DISMISSED: &str = "dismissed";

/// The copies in `dir`, newest first. A folder that doesn't exist yet has none.
pub fn copies(dir: &Path) -> Result<Vec<PathBuf>, String> {
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error.to_string()),
    };
    let mut copies = Vec::new();
    for entry in entries {
        let path = entry.map_err(|error| error.to_string())?.path();
        if is_copy(&path) {
            copies.push(path);
        }
    }
    // The names begin with a fixed-width time, so the newest sorts last.
    copies.sort_by(|a, b| b.file_name().cmp(&a.file_name()));
    Ok(copies)
}

/// Whether `path` is named as a copy is: by its time, then its group and file.
fn is_copy(path: &Path) -> bool {
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let (time, rest) = name.split_once('-').unwrap_or_default();
    !rest.is_empty() && !time.is_empty() && time.bytes().all(|byte| byte.is_ascii_digit())
}

/// The newest copy the notice wasn't dismissed for: the notice should show it. A copy kept after
/// the clock was set back sorts below the ones seen, and is still found.
pub fn pending(dir: &Path) -> Result<Option<PathBuf>, String> {
    let copies = copies(dir)?;
    if let Some(seen) = read_if_there(&dir.join(SEEN))? {
        let seen: Vec<&str> = seen.lines().collect();
        return Ok(copies
            .into_iter()
            .find(|copy| !seen.contains(&name_of(copy).as_str())));
    }
    // An earlier Orin's note: only copies newer than the one it names are new.
    let seen = read_if_there(&dir.join(DISMISSED))?.unwrap_or_default();
    Ok(copies
        .into_iter()
        .next()
        .filter(|newest| name_of(newest).as_str() > seen.trim()))
}

fn name_of(copy: &Path) -> String {
    copy.file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}

/// The text of `path`; `None` when there is no such file.
fn read_if_there(path: &Path) -> Result<Option<String>, String> {
    match fs::read_to_string(path) {
        Ok(text) => Ok(Some(text)),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error.to_string()),
    }
}

/// Remember the notice as dismissed for every copy there is, then prune. Returns how many copies
/// were pruned; one that can't be deleted is logged and tried again at the next dismissal.
pub fn dismiss(dir: &Path) -> Result<usize, String> {
    let names: Vec<String> = copies(dir)?.iter().map(|copy| name_of(copy)).collect();
    if !names.is_empty() {
        write_atomic(dir, &dir.join(SEEN), names.join("\n").as_bytes())?;
        match fs::remove_file(dir.join(DISMISSED)) {
            Err(error) if error.kind() != ErrorKind::NotFound => return Err(error.to_string()),
            _ => {}
        }
    }
    Ok(prune(copies(dir)?, SystemTime::now()))
}

/// Delete the copies (newest first) beyond the count cap, and those older than the age cap at
/// `now`. Returns how many were deleted.
fn prune(copies: Vec<PathBuf>, now: SystemTime) -> usize {
    let mut removed = 0;
    for (index, copy) in copies.into_iter().enumerate() {
        match prune_copy(&copy, index, now) {
            Ok(pruned) => removed += usize::from(pruned),
            Err(error) => {
                tracing::warn!(target: "orin::exit", %error, copy = %copy.display(), "Recovery copy not pruned");
            }
        }
    }
    removed
}

/// Delete `copy`, the one at `index` from the newest, when it is past a cap.
fn prune_copy(copy: &Path, index: usize, now: SystemTime) -> std::io::Result<bool> {
    let age = now
        .duration_since(fs::metadata(copy)?.modified()?)
        .unwrap_or_default();
    let past = index >= MAX_COPIES || age > MAX_AGE;
    if past {
        fs::remove_file(copy)?;
    }
    Ok(past)
}

#[cfg(test)]
mod tests {
    use super::super::{Unsaved, keep, keep_at};
    use super::{MAX_AGE, MAX_COPIES, copies, dismiss, pending, prune};
    use std::{
        fs,
        path::Path,
        time::{Duration, SystemTime},
    };

    fn unsaved<'a>(file: &'a Path, text: &'a str) -> Unsaved<'a> {
        Unsaved { file, text }
    }

    fn text_of(copy: &Path) -> String {
        fs::read_to_string(copy).expect("the copy reads back")
    }

    #[test]
    fn regression_a_copy_kept_after_the_clock_went_back_is_announced() {
        // Its name sorted below the dismissed one, so it was taken for one already seen.
        let directory = tempfile::tempdir().expect("a temporary folder");
        let dir = directory.path();
        keep_at(dir, 0, &unsaved(Path::new("a.rs"), "first"), 200).expect("kept");
        dismiss(dir).expect("dismissed");
        keep_at(dir, 0, &unsaved(Path::new("a.rs"), "second"), 100).expect("kept");
        let shown = pending(dir).expect("checked").expect("announced");
        assert_eq!(text_of(&shown), "second");
    }

    #[test]
    fn regression_a_new_copy_is_announced_until_the_notice_is_dismissed() {
        let directory = tempfile::tempdir().expect("a temporary folder");
        let dir = directory.path();
        assert_eq!(pending(dir).expect("no folder yet"), None);
        keep_at(dir, 0, &unsaved(Path::new("a.rs"), "first"), 100).expect("kept");
        assert!(pending(dir).expect("checked").is_some());
        dismiss(dir).expect("dismissed");
        assert!(
            pending(dir).expect("checked").is_none(),
            "remembered after dismissal"
        );
        keep_at(dir, 0, &unsaved(Path::new("a.rs"), "second"), 200).expect("kept");
        assert!(
            pending(dir).expect("checked").is_some(),
            "a new copy is announced again"
        );
    }

    #[test]
    fn regression_a_dismissed_notice_stays_away_once_its_copy_is_deleted() {
        // The copy before it was then the newest, and not the one dismissed, so it was announced.
        let directory = tempfile::tempdir().expect("a temporary folder");
        let dir = directory.path();
        keep_at(dir, 0, &unsaved(Path::new("a.rs"), "first"), 100).expect("kept");
        let newest = keep_at(dir, 0, &unsaved(Path::new("a.rs"), "second"), 200).expect("kept");
        dismiss(dir).expect("dismissed");
        fs::remove_file(newest).expect("restored by hand and deleted");
        assert_eq!(pending(dir).expect("checked"), None);
    }

    #[test]
    fn regression_nothing_is_pruned_before_the_notice_is_dismissed() {
        let directory = tempfile::tempdir().expect("a temporary folder");
        let dir = directory.path();
        for millis in 0..(MAX_COPIES as u128 + 2) {
            keep_at(dir, 0, &unsaved(Path::new("a.rs"), "text"), 1000 + millis).expect("kept");
        }
        assert_eq!(copies(dir).expect("listed").len(), MAX_COPIES + 2);
    }

    #[test]
    fn regression_dismissing_prunes_beyond_the_count_cap_and_keeps_the_newest() {
        let directory = tempfile::tempdir().expect("a temporary folder");
        let dir = directory.path();
        for millis in 0..(MAX_COPIES as u128 + 2) {
            let text = format!("text {millis}");
            keep_at(dir, 0, &unsaved(Path::new("a.rs"), &text), 1000 + millis).expect("kept");
        }
        assert_eq!(dismiss(dir).expect("dismissed"), 2);
        let listed = copies(dir).expect("listed");
        assert_eq!(listed.len(), MAX_COPIES);
        assert!(
            text_of(&listed[0]).contains("text 11"),
            "the newest text is kept"
        );
    }

    #[test]
    fn regression_pruning_removes_copies_older_than_the_age_cap() {
        let directory = tempfile::tempdir().expect("a temporary folder");
        let dir = directory.path();
        keep(dir, 0, &unsaved(Path::new("a.rs"), "old")).expect("kept");
        let later = SystemTime::now() + MAX_AGE + Duration::from_secs(60);
        assert_eq!(prune(copies(dir).expect("listed"), later), 1);
        assert!(copies(dir).expect("listed").is_empty());
    }

    #[test]
    fn regression_a_copy_that_cannot_be_pruned_does_not_stop_the_rest() {
        let directory = tempfile::tempdir().expect("a temporary folder");
        let dir = directory.path();
        keep(dir, 0, &unsaved(Path::new("a.rs"), "old")).expect("kept");
        let mut listed = copies(dir).expect("listed");
        listed.insert(0, dir.join("gone"));
        let later = SystemTime::now() + MAX_AGE + Duration::from_secs(60);
        assert_eq!(prune(listed, later), 1);
    }
}
