// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/30 05:41:51.676574
//+ Revised: 	2026/11/30 05:41:51.676574
// -----------------------------------------------------------------------------

//! The files a message may mention, read from real repositories and plain folders.

use super::repository;
use orin_project::{Ignored, MAX_MENTIONABLE, Project, ProjectError};
use std::fs;
use tempfile::TempDir;

fn listed(project: &Project, ignored: Ignored) -> Vec<String> {
    project.mentionable_paths(ignored).unwrap().paths
}

#[test]
fn integration_an_ignored_file_is_left_out_unless_asked_for() {
    let directory = repository();
    let root = directory.path();
    fs::write(root.join(".gitignore"), "build/\n").unwrap();
    fs::create_dir(root.join("build")).unwrap();
    fs::write(root.join("build/out.bin"), "x").unwrap();
    fs::create_dir(root.join("src")).unwrap();
    fs::write(root.join("src/app.rs"), "fn main() {}\n").unwrap();
    let project = Project::open(root).unwrap();
    let left_out = listed(&project, Ignored::LeftOut);
    assert_eq!(
        left_out,
        [".gitignore", "example.rs", "src/app.rs", "src/"],
        "untracked files too"
    );
    let included = listed(&project, Ignored::Included);
    assert!(
        included.contains(&"build/out.bin".to_owned()) && included.contains(&"build/".to_owned())
    );
}

#[test]
fn integration_the_repository_exclude_file_is_respected() {
    let directory = repository();
    let root = directory.path();
    fs::write(root.join(".git/info/exclude"), "secret.txt\n").unwrap();
    fs::write(root.join("secret.txt"), "x").unwrap();
    let project = Project::open(root).unwrap();
    assert!(!listed(&project, Ignored::LeftOut).contains(&"secret.txt".to_owned()));
    assert!(listed(&project, Ignored::Included).contains(&"secret.txt".to_owned()));
}

#[test]
fn integration_outside_git_the_folder_is_walked_without_its_git_store() {
    let directory = TempDir::new().unwrap();
    let root = directory.path();
    fs::create_dir_all(root.join(".git/objects")).unwrap();
    fs::write(root.join(".git/objects/blob"), "x").unwrap();
    fs::create_dir(root.join("docs")).unwrap();
    fs::write(root.join("docs/my notes.md"), "x").unwrap();
    let project = Project::open(root).unwrap();
    assert_eq!(
        listed(&project, Ignored::LeftOut),
        ["docs/my notes.md", "docs/"]
    );
}

#[test]
fn integration_past_50000_files_the_list_is_cut() {
    let directory = TempDir::new().unwrap();
    let root = directory.path();
    for folder in 0..=(MAX_MENTIONABLE / 1_000) {
        let path = root.join(format!("f{folder}"));
        fs::create_dir(&path).unwrap();
        for file in 0..1_000 {
            fs::write(path.join(format!("{file}")), "").unwrap();
        }
    }
    let project = Project::open(root).unwrap();
    let listed = project.mentionable_paths(Ignored::LeftOut).unwrap();
    assert!(listed.cut);
    let files = listed
        .paths
        .iter()
        .filter(|path| !path.ends_with('/'))
        .count();
    assert_eq!(files, MAX_MENTIONABLE);
}

#[test]
fn integration_a_failing_git_call_returns_its_error() {
    let directory = repository();
    fs::write(directory.path().join(".git/index"), "not an index").unwrap();
    let project = Project::open(directory.path()).unwrap();
    let error = project.mentionable_paths(Ignored::LeftOut).unwrap_err();
    assert!(
        matches!(&error, ProjectError::Git(message) if !message.is_empty()),
        "{error}"
    );
}
