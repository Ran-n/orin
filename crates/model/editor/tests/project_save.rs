// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/11 17:34:19.281382
//+ Revised: 	2026/11/25 19:50:53.291199
// -----------------------------------------------------------------------------

//! Editing a project's file and saving it, from opening to the bytes on disk.

use orin_editor::EditorDocument;
use orin_project::{MAX_FILE_BYTES, Project, ProjectError};

use std::{fs, path::Path};
use tempfile::TempDir;

#[path = "project_save/conflicts.rs"]
mod conflicts;
#[cfg(unix)]
#[path = "project_save/ownership.rs"]
mod ownership;

fn fixture() -> (TempDir, Project) {
    let directory = TempDir::new().unwrap();
    fs::write(directory.path().join("file.rs"), "before 🌱\n").unwrap();
    let project = Project::open(directory.path()).unwrap();
    (directory, project)
}

#[test]
fn atomic_save_updates_snapshot_and_supports_a_second_save() {
    let (directory, project) = fixture();
    let original = project.read_file(Path::new("file.rs")).unwrap();
    let saved = project.save_file(&original, "after é\n").unwrap();
    assert_eq!(saved.text, "after é\n");
    assert_eq!(saved.byte_len, saved.text.len());
    assert_eq!(
        fs::read_to_string(directory.path().join("file.rs")).unwrap(),
        saved.text
    );
    assert_eq!(
        project.read_file(Path::new("file.rs")).unwrap().version,
        saved.version
    );
    assert_ne!(saved.version, original.version);
    let saved_again = project.save_file(&saved, "third\n").unwrap();
    assert_eq!(saved_again.text, "third\n");
    assert_eq!(fs::read_dir(directory.path()).unwrap().count(), 1);
}

#[test]
fn invalid_replacements_and_readonly_files_leave_original_unchanged() {
    let (directory, project) = fixture();
    let original = project.read_file(Path::new("file.rs")).unwrap();
    assert!(matches!(
        project.save_file(&original, &"x".repeat(MAX_FILE_BYTES + 1)),
        Err(ProjectError::TooLarge)
    ));
    assert!(matches!(
        project.save_file(&original, "bad\0text"),
        Err(ProjectError::Binary)
    ));
    let path = directory.path().join("file.rs");
    let original_permissions = fs::metadata(&path).unwrap().permissions();
    let mut permissions = original_permissions.clone();
    permissions.set_readonly(true);
    fs::set_permissions(&path, permissions).unwrap();
    assert!(matches!(
        project.save_file(&original, "manual"),
        Err(ProjectError::Io { .. })
    ));
    assert_eq!(fs::read_to_string(&path).unwrap(), original.text);
    fs::set_permissions(path, original_permissions).unwrap();
    assert_eq!(fs::read_dir(directory.path()).unwrap().count(), 1);
}

#[cfg(unix)]
#[test]
fn atomic_save_preserves_unix_permissions() {
    use std::os::unix::fs::PermissionsExt;
    let (directory, project) = fixture();
    let path = directory.path().join("file.rs");
    fs::set_permissions(&path, fs::Permissions::from_mode(0o640)).unwrap();
    let original = project.read_file(Path::new("file.rs")).unwrap();
    project.save_file(&original, "manual").unwrap();
    assert_eq!(
        fs::metadata(path).unwrap().permissions().mode() & 0o777,
        0o640
    );
}

#[cfg(windows)]
#[test]
fn failed_atomic_replace_preserves_original_and_cleans_temporary_file() {
    use std::{fs::OpenOptions, os::windows::fs::OpenOptionsExt};
    let (directory, project) = fixture();
    let path = directory.path().join("file.rs");
    let original = project.read_file(Path::new("file.rs")).unwrap();
    // Allow the two stale-version reads, but refuse deletion/rename at atomic commit.
    let _lock = OpenOptions::new()
        .read(true)
        .share_mode(3)
        .open(&path)
        .unwrap();
    assert!(matches!(
        project.save_file(&original, "manual"),
        Err(ProjectError::Io { .. })
    ));
    assert_eq!(fs::read_to_string(&path).unwrap(), original.text);
    assert_eq!(fs::read_dir(directory.path()).unwrap().count(), 1);
}

#[cfg(unix)]
#[test]
fn saving_through_internal_symlinks_preserves_the_link() {
    use std::os::unix::fs::symlink;
    let (directory, project) = fixture();
    let alias = directory.path().join("alias.rs");
    symlink("file.rs", &alias).unwrap();
    let original = project.read_file(Path::new("alias.rs")).unwrap();
    let saved = project.save_file(&original, "manual").unwrap();
    assert!(
        fs::symlink_metadata(alias)
            .unwrap()
            .file_type()
            .is_symlink()
    );
    assert_eq!(saved.relative_path, Path::new("alias.rs"));
    assert_eq!(
        fs::read_to_string(directory.path().join("file.rs")).unwrap(),
        "manual"
    );
}

const MARK: &[u8] = "\u{feff}".as_bytes();

#[test]
fn regression_a_byte_order_mark_is_not_text_and_stays_first() {
    // It was the text's first character: typing at the start of the file put text before it.
    let (directory, project) = fixture();
    let path = directory.path().join("file.rs");
    fs::write(&path, [MARK, b"using a;\n"].concat()).unwrap();
    let file = project.read_file(Path::new("file.rs")).unwrap();
    assert_eq!(file.text, "using a;\n");
    assert_eq!(file.byte_len, MARK.len() + file.text.len());
    let mut document = EditorDocument::from_file(file);
    document.buffer_mut().replace(0..0, "// ").unwrap();
    for _ in 0..2 {
        let saved = project
            .save_file(document.original(), document.buffer().text())
            .unwrap();
        assert_eq!(fs::read(&path).unwrap(), [MARK, b"// using a;\n"].concat());
        assert_eq!(saved, project.read_file(Path::new("file.rs")).unwrap());
        document.accept_saved(saved).unwrap();
    }
}

#[test]
fn unit_a_byte_order_mark_counts_towards_the_size_limit() {
    let (directory, project) = fixture();
    fs::write(directory.path().join("file.rs"), MARK).unwrap();
    let file = project.read_file(Path::new("file.rs")).unwrap();
    let longest = "x".repeat(MAX_FILE_BYTES - MARK.len());
    assert!(matches!(
        project.save_file(&file, &format!("{longest}x")),
        Err(ProjectError::TooLarge)
    ));
    let saved = project.save_file(&file, &longest).unwrap();
    assert_eq!(saved.byte_len, MAX_FILE_BYTES);
    project.read_file(Path::new("file.rs")).unwrap();
}

#[test]
fn unit_a_mark_typed_at_the_start_of_a_text_saves_again_without_a_conflict() {
    let (_directory, project) = fixture();
    let file = project.read_file(Path::new("file.rs")).unwrap();
    let saved = project.save_file(&file, "\u{feff}typed").unwrap();
    let again = project.save_file(&saved, "\u{feff}typed more").unwrap();
    let on_disk = project.read_file(Path::new("file.rs")).unwrap();
    assert_eq!(on_disk.text, "typed more");
    assert!(again.is_same_as(&on_disk));
}
