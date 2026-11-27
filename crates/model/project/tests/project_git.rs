// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/11 15:12:37.263702
//+ Revised: 	2026/11/25 19:50:54.586280
// -----------------------------------------------------------------------------

//! Git diffs of real repositories: what is shown, and that nothing the repository names runs.

use std::fs;

use orin_project::{DiffChanges, FileStatus, Project, ProjectError};
use std::path::Path;
use std::process::Command;
use tempfile::TempDir;

#[path = "project_git/filters.rs"]
mod filters;
#[path = "project_git/head.rs"]
mod head;
#[path = "project_git/status.rs"]
mod status;
#[path = "project_git/submodules.rs"]
mod submodules;

fn git(root: &Path, arguments: &[&str]) {
    let output = Command::new("git")
        .arg("-C")
        .arg(root)
        .args([
            "-c",
            "user.name=Orin Test",
            "-c",
            "user.email=test@example.invalid",
            "-c",
            "commit.gpgsign=false",
            "-c",
            "core.hooksPath=",
        ])
        .args(arguments)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

fn repository() -> TempDir {
    let directory = TempDir::new().unwrap();
    git(directory.path(), &["init"]);
    git(
        directory.path(),
        &["symbolic-ref", "HEAD", "refs/heads/main"],
    );
    fs::write(directory.path().join("example.rs"), "before\n").unwrap();
    git(directory.path(), &["add", "--", "example.rs"]);
    git(directory.path(), &["commit", "-m", "fixture"]);
    directory
}

#[test]
fn regression_a_file_in_another_encoding_still_shows_its_diff_and_status() {
    // One byte that isn't UTF-8 used to fail the whole diff and every status decoration.
    let directory = repository();
    let project = Project::open(directory.path()).unwrap();
    fs::write(directory.path().join("latin1.txt"), b"caf\xe9 before\n").unwrap();
    git(directory.path(), &["add", "--", "latin1.txt"]);
    git(directory.path(), &["commit", "-m", "latin-1 file"]);
    fs::write(directory.path().join("latin1.txt"), b"caf\xe9 after\n").unwrap();
    let diff = project
        .git_diff(Path::new("latin1.txt"), DiffChanges::Unstaged)
        .unwrap();
    assert!(diff.contains("-caf\u{fffd} before"), "{diff}");
    assert!(diff.contains("+caf\u{fffd} after"), "{diff}");
    let status = project.git_status().unwrap().expect("a repository");
    assert_eq!(
        status.files.get(Path::new("latin1.txt")),
        Some(&FileStatus::Modified)
    );
}

#[test]
fn distinguishes_unstaged_and_staged_file_changes() {
    let directory = repository();
    let project = Project::open(directory.path()).unwrap();
    fs::write(directory.path().join("example.rs"), "after\n").unwrap();
    let diff = project
        .git_diff(Path::new("example.rs"), DiffChanges::Unstaged)
        .unwrap();
    assert!(diff.contains("-before"));
    assert!(diff.contains("+after"));
    assert!(!diff.contains("\u{1b}["));
    assert!(
        project
            .git_diff(Path::new("example.rs"), DiffChanges::Staged)
            .unwrap()
            .is_empty()
    );
    git(directory.path(), &["add", "--", "example.rs"]);
    assert!(
        project
            .git_diff(Path::new("example.rs"), DiffChanges::Unstaged)
            .unwrap()
            .is_empty()
    );
    assert!(
        project
            .git_diff(Path::new("example.rs"), DiffChanges::Staged)
            .unwrap()
            .contains("+after")
    );
}

#[test]
fn diffs_deleted_files_and_keeps_pathspecs_literal() {
    let directory = repository();
    fs::write(directory.path().join("[file].rs"), "before\n").unwrap();
    git(directory.path(), &["add", "--", "[file].rs"]);
    git(directory.path(), &["commit", "-m", "literal filename"]);
    fs::write(directory.path().join("[file].rs"), "literal\n").unwrap();
    let project = Project::open(directory.path()).unwrap();
    assert!(
        project
            .git_diff(Path::new("[file].rs"), DiffChanges::Unstaged)
            .unwrap()
            .contains("+literal")
    );
    fs::remove_file(directory.path().join("example.rs")).unwrap();
    assert!(
        project
            .git_diff(Path::new("example.rs"), DiffChanges::Unstaged)
            .unwrap()
            .contains("-before")
    );
}

#[test]
fn regression_a_diff_names_its_file_as_it_is_spelled() {
    // `café.txt` was shown as "caf\303\251.txt".
    let directory = repository();
    fs::write(directory.path().join("café.txt"), "before\n").unwrap();
    git(directory.path(), &["add", "--", "café.txt"]);
    let project = Project::open(directory.path()).unwrap();
    let staged = project.git_diff(Path::new("café.txt"), DiffChanges::Staged);
    assert!(staged.unwrap().contains("+++ b/café.txt"));
    fs::write(directory.path().join("café.txt"), "after\n").unwrap();
    let unstaged = project.git_diff(Path::new("café.txt"), DiffChanges::Unstaged);
    assert!(unstaged.unwrap().contains("+++ b/café.txt"));
}

#[test]
fn reports_non_git_projects_without_silent_empty_diff() {
    let directory = TempDir::new().unwrap();
    fs::write(directory.path().join("file"), "text").unwrap();
    let project = Project::open(directory.path()).unwrap();
    assert!(matches!(
        project.git_diff(Path::new("file"), DiffChanges::Unstaged),
        Err(ProjectError::Git(_))
    ));
}

#[test]
fn external_diff_configuration_is_never_executed() {
    let directory = repository();
    git(
        directory.path(),
        &["config", "diff.external", "a-command-that-does-not-exist"],
    );
    fs::write(directory.path().join("example.rs"), "safe\n").unwrap();
    let project = Project::open(directory.path()).unwrap();
    assert!(
        project
            .git_diff(Path::new("example.rs"), DiffChanges::Unstaged)
            .unwrap()
            .contains("+safe")
    );
}
