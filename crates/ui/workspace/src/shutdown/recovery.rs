// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/24 04:32:49.153785
//+ Revised: 	2026/11/25 19:51:11.562323
// -----------------------------------------------------------------------------

//! Unsaved text kept when the session ends: a recovery copy per editor group per session, in a
//! folder beside the settings file. Copies are written atomically, capped at the largest file
//! Orin opens, and never written to the project file. Listing, the start-up notice, and pruning
//! are in `pruning`.

mod pruning;

pub use pruning::{dismiss, pending};

use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};
use tempfile::NamedTempFile;

/// The folder beside the settings file that holds the recovery copies.
pub const FOLDER: &str = "recovery";
/// The largest text a recovery copy holds: the largest file Orin will open.
pub const MAX_RECOVERY_BYTES: usize = orin_project::MAX_FILE_BYTES;

/// The most characters of the file's path a copy's name keeps: its end, with the name and type.
const MAX_NAME_CHARS: usize = 80;

/// Unsaved text, and the file it belongs to.
pub struct Unsaved<'a> {
    pub file: &'a Path,
    pub text: &'a str,
}

/// Write the unsaved text to a new copy for editor group `group` in `dir`, named by when it was
/// kept. Returns the copy's path.
pub fn keep(dir: &Path, group: usize, unsaved: &Unsaved) -> Result<PathBuf, String> {
    keep_at(dir, group, unsaved, millis_now())
}

/// [`keep`], naming the copy by the time `millis` (milliseconds since the Unix epoch).
fn keep_at(dir: &Path, group: usize, unsaved: &Unsaved, millis: u128) -> Result<PathBuf, String> {
    let (text, file) = (unsaved.text, unsaved.file);
    if text.len() > MAX_RECOVERY_BYTES {
        return Err(format!(
            "{} bytes is over the {MAX_RECOVERY_BYTES}-byte limit for a recovery copy",
            text.len()
        ));
    }
    let target = dir.join(format!("{millis:013}-{group}-{}", flat_name(file)));
    write_atomic(dir, &target, text.as_bytes())?;
    Ok(target)
}

/// `file`'s path as one file name, so the copy says which file it is of and opens as that type.
fn flat_name(file: &Path) -> String {
    let flat = file.to_string_lossy().replace(refused_in_names, "_");
    let skipped = flat.chars().count().saturating_sub(MAX_NAME_CHARS);
    flat.chars().skip(skipped).collect()
}

/// Whether some system refuses `character` in a file name: a copy is named the same on them all.
fn refused_in_names(character: char) -> bool {
    character.is_control() || r#"/\:<>"|?*"#.contains(character)
}

/// Write `bytes` to `target` through a temporary file in `dir`, so a reader never sees half.
fn write_atomic(dir: &Path, target: &Path, bytes: &[u8]) -> Result<(), String> {
    fs::create_dir_all(dir).map_err(|error| error.to_string())?;
    let mut temporary = NamedTempFile::new_in(dir).map_err(|error| error.to_string())?;
    temporary
        .write_all(bytes)
        .and_then(|()| temporary.as_file().sync_all())
        .map_err(|error| error.to_string())?;
    temporary
        .persist(target)
        .map_err(|error| error.error.to_string())?;
    Ok(())
}

fn millis_now() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis()
}

#[cfg(test)]
mod tests {
    use super::pruning::copies;
    use super::{MAX_RECOVERY_BYTES, Unsaved, flat_name, keep, keep_at};
    use std::{fs, path::Path};

    fn unsaved<'a>(file: &'a Path, text: &'a str) -> Unsaved<'a> {
        Unsaved { file, text }
    }

    #[test]
    fn regression_unsaved_text_is_kept_beside_the_settings_and_not_in_the_project() {
        let directory = tempfile::tempdir().expect("a temporary folder");
        let project = directory.path().join("project");
        fs::create_dir_all(&project).expect("a project folder");
        let file = project.join("main.rs");
        fs::write(&file, "saved").expect("the project file");
        let recovery = directory.path().join("recovery");
        keep(&recovery, 0, &unsaved(Path::new("main.rs"), "typed")).expect("the copy is kept");
        let listed = copies(&recovery).expect("listed");
        let text = fs::read_to_string(&listed[0]).expect("the copy reads back");
        assert_eq!(text, "typed", "the text itself, to copy back");
        assert!(listed[0].to_string_lossy().ends_with("main.rs"));
        assert_eq!(
            fs::read_to_string(&file).expect("the project file"),
            "saved"
        );
    }

    #[test]
    fn regression_copies_are_kept_per_session_and_listed_newest_first() {
        let directory = tempfile::tempdir().expect("a temporary folder");
        let dir = directory.path();
        keep_at(dir, 0, &unsaved(Path::new("a.rs"), "older"), 100).expect("kept");
        keep_at(dir, 1, &unsaved(Path::new("b.rs"), "newer"), 200).expect("kept");
        let listed = copies(dir).expect("listed");
        let newest = fs::read_to_string(&listed[0]).expect("reads back");
        assert!(newest.contains("newer"), "{newest}");
    }

    #[test]
    fn unit_a_copys_name_holds_the_end_of_its_files_path_and_stays_in_its_folder() {
        let directory = tempfile::tempdir().expect("a temporary folder");
        let long = format!("src/{}/../main.rs", "deep/".repeat(60));
        let copy = keep_at(directory.path(), 1, &unsaved(Path::new(&long), "x"), 7).expect("kept");
        assert_eq!(copy.parent(), Some(directory.path()));
        let name = copy.file_name().expect("a name").to_string_lossy();
        assert!(name.starts_with("0000000000007-1-"), "{name}");
        assert!(name.ends_with("main.rs") && name.len() < 120, "{name}");
    }

    #[test]
    fn regression_a_copys_name_has_no_character_a_file_name_may_not_have() {
        let name = flat_name(Path::new("\\\\?\\C:\\a<b>\"c|d*\u{7}.rs"));
        let refused = |c: char| c.is_control() || r#"<>:"/\|?*"#.contains(c);
        assert!(!name.contains(refused), "{name}");
        assert!(name.ends_with(".rs"), "{name}");
    }

    #[test]
    fn regression_text_over_the_limit_is_refused_and_no_copy_is_written() {
        let directory = tempfile::tempdir().expect("a temporary folder");
        let text = "x".repeat(MAX_RECOVERY_BYTES + 1);
        let error = keep(directory.path(), 0, &unsaved(Path::new("big.txt"), &text))
            .expect_err("over the limit");
        assert!(error.contains("limit"), "{error}");
        assert!(copies(directory.path()).expect("listed").is_empty());
    }
}
