// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 12:25:49.418827
//+ Revised: 	2026/11/16 12:25:49.418827
// -----------------------------------------------------------------------------

//! A file that changed on disk since it was read is never overwritten.

use super::*;

#[test]
fn stale_agent_changes_are_preserved_and_unsaved_buffer_is_kept() {
    let (directory, project) = fixture();
    let original = project.read_file(Path::new("file.rs")).unwrap();
    let mut document = EditorDocument::from_file(original);
    let length = document.buffer().text().len();
    document.buffer_mut().replace(0..length, "manual").unwrap();
    fs::write(directory.path().join("file.rs"), "agent change").unwrap();
    assert!(matches!(
        project.save_file(document.original(), document.buffer().text()),
        Err(ProjectError::Conflict)
    ));
    assert_eq!(
        fs::read_to_string(directory.path().join("file.rs")).unwrap(),
        "agent change"
    );
    assert_eq!(document.buffer().text(), "manual");
    assert!(document.is_dirty());
    assert_eq!(fs::read_dir(directory.path()).unwrap().count(), 1);
}

#[test]
fn deleted_or_replaced_files_cannot_be_silently_recreated_or_overwritten() {
    let (directory, project) = fixture();
    let original = project.read_file(Path::new("file.rs")).unwrap();
    let path = directory.path().join("file.rs");
    fs::rename(&path, directory.path().join("renamed.rs")).unwrap();
    assert!(matches!(
        project.save_file(&original, "manual"),
        Err(ProjectError::Conflict)
    ));
    assert!(!path.exists());
    fs::write(&path, &original.text).unwrap();
    assert!(matches!(
        project.save_file(&original, "manual"),
        Err(ProjectError::Conflict)
    ));
    assert_eq!(fs::read_to_string(path).unwrap(), original.text);
}

#[cfg(unix)]
#[test]
fn retargeted_symlinks_are_conflicts_even_with_identical_bytes() {
    use std::os::unix::fs::symlink;
    let (directory, project) = fixture();
    fs::write(directory.path().join("other.rs"), "before 🌱\n").unwrap();
    let alias = directory.path().join("alias.rs");
    symlink("file.rs", &alias).unwrap();
    let original = project.read_file(Path::new("alias.rs")).unwrap();
    fs::remove_file(&alias).unwrap();
    symlink("other.rs", &alias).unwrap();
    assert!(matches!(
        project.save_file(&original, "manual"),
        Err(ProjectError::Conflict)
    ));
    assert_eq!(
        fs::read_to_string(directory.path().join("other.rs")).unwrap(),
        original.text
    );
}

#[cfg(windows)]
#[test]
fn retargeted_directory_junctions_are_conflicts_even_with_identical_bytes() {
    use std::os::windows::process::CommandExt;
    let directory = TempDir::new().unwrap();
    for name in ["first", "second"] {
        fs::create_dir(directory.path().join(name)).unwrap();
        fs::write(directory.path().join(name).join("file"), "same").unwrap();
    }
    let alias = directory.path().join("alias");
    let make_junction = |target: &str| {
        let output = std::process::Command::new("cmd")
            .args(["/C", "mklink", "/J"])
            .arg(&alias)
            .arg(directory.path().join(target))
            .creation_flags(0x0800_0000)
            .output()
            .unwrap();
        assert!(output.status.success());
    };
    make_junction("first");
    let project = Project::open(directory.path()).unwrap();
    let original = project.read_file(Path::new("alias/file")).unwrap();
    fs::remove_dir(&alias).unwrap();
    make_junction("second");
    assert!(matches!(
        project.save_file(&original, "manual"),
        Err(ProjectError::Conflict)
    ));
    assert_eq!(
        fs::read_to_string(directory.path().join("second/file")).unwrap(),
        "same"
    );
}
