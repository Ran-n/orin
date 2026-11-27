// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 12:25:49.237959
//+ Revised: 	2026/11/18 18:40:16.219321
// -----------------------------------------------------------------------------

//! Paths stay inside the project: listings, traversal, and symbolic links.

use super::*;

#[test]
fn opens_canonical_directory_and_lists_directories_first() {
    let directory = TempDir::new().unwrap();
    for name in ["zeta", "alpha", ".git", "target", "build"] {
        fs::create_dir(directory.path().join(name)).unwrap();
    }
    fs::write(directory.path().join("b.rs"), "b").unwrap();
    fs::write(directory.path().join("a.rs"), "a").unwrap();
    let project = Project::open(directory.path()).unwrap();
    assert_eq!(project.root(), directory.path().canonicalize().unwrap());
    let entries = project.list_dir(Path::new("")).unwrap();
    assert_eq!(
        entries
            .iter()
            .map(|entry| entry.name.as_str())
            .collect::<Vec<_>>(),
        ["alpha", "build", "target", "zeta", "a.rs", "b.rs"],
        "only .git is hidden; build output is listed (and dimmed by the Files column)"
    );
    assert!(entries[0].is_dir);
    assert!(!entries[5].is_dir);
}

#[test]
fn rejects_absolute_paths_and_parent_traversal_for_every_operation() {
    let directory = TempDir::new().unwrap();
    let project = Project::open(directory.path()).unwrap();
    for path in [
        Path::new("../outside"),
        Path::new("sub/../../outside"),
        directory.path(),
    ] {
        assert!(matches!(
            project.read_file(path),
            Err(ProjectError::InvalidPath)
        ));
        assert!(matches!(
            project.list_dir(path),
            Err(ProjectError::InvalidPath)
        ));
        assert!(matches!(
            project.git_diff(path, DiffChanges::Unstaged),
            Err(ProjectError::InvalidPath)
        ));
    }
}

#[cfg(unix)]
#[test]
fn external_symlinks_are_hidden_and_cannot_be_read_or_diffed() {
    use std::os::unix::fs::symlink;
    let directory = TempDir::new().unwrap();
    let outside = TempDir::new().unwrap();
    fs::write(outside.path().join("secret"), "private").unwrap();
    symlink(outside.path(), directory.path().join("escape")).unwrap();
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
        project.git_diff(Path::new("escape/secret"), DiffChanges::Unstaged),
        Err(ProjectError::OutsideRoot)
    ));
}

#[cfg(unix)]
#[test]
fn internal_symlinks_remain_project_relative() {
    use std::os::unix::fs::symlink;
    let directory = TempDir::new().unwrap();
    fs::write(directory.path().join("source"), "text").unwrap();
    symlink("source", directory.path().join("alias")).unwrap();
    let file = Project::open(directory.path())
        .unwrap()
        .read_file(Path::new("alias"))
        .unwrap();
    assert_eq!(file.relative_path, Path::new("alias"));
    assert_eq!(file.text, "text");
}

#[test]
fn regression_a_broken_symlink_does_not_hide_the_folder() {
    let directory = TempDir::new().unwrap();
    fs::write(directory.path().join("kept"), "text").unwrap();
    let link = directory.path().join("dangling");
    #[cfg(unix)]
    std::os::unix::fs::symlink("deleted-target", &link).unwrap();
    #[cfg(windows)]
    if std::os::windows::fs::symlink_file("deleted-target", &link).is_err() {
        // Creating symlinks needs Developer Mode or elevation on Windows; nothing to test then.
        return;
    }
    let entries = Project::open(directory.path())
        .unwrap()
        .list_dir(Path::new(""))
        .unwrap();
    let names: Vec<_> = entries.iter().map(|entry| entry.name.as_str()).collect();
    assert_eq!(names, ["kept"]);
}
