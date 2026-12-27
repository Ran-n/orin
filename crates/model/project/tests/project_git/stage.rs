/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 01:24:47.424508
+ Revised: 	2026/12/27 03:49:34.331579
*/

//! Staging a file: what is staged, and what is refused.

use super::*;

/// The paths staged for the next commit.
fn staged(root: &Path) -> String {
    let output = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["diff", "--cached", "--name-only"])
        .output()
        .unwrap();
    assert!(output.status.success());
    String::from_utf8(output.stdout).unwrap()
}

#[test]
fn integration_a_changed_file_is_staged() {
    let directory = repository();
    fs::write(directory.path().join("example.rs"), "after\n").unwrap();
    fs::write(directory.path().join("other.rs"), "untouched\n").unwrap();
    let project = Project::open(directory.path()).unwrap();
    project.git_stage(Path::new("example.rs")).unwrap();
    assert_eq!(staged(directory.path()), "example.rs\n");
}

#[test]
fn integration_a_removed_file_stages_its_removal() {
    let directory = repository();
    fs::remove_file(directory.path().join("example.rs")).unwrap();
    let project = Project::open(directory.path()).unwrap();
    project.git_stage(Path::new("example.rs")).unwrap();
    assert_eq!(staged(directory.path()), "example.rs\n");
}

#[test]
fn integration_a_path_starting_with_a_dash_is_taken_literally() {
    let directory = repository();
    fs::write(directory.path().join("-A"), "dash\n").unwrap();
    fs::write(directory.path().join("other.rs"), "untouched\n").unwrap();
    let project = Project::open(directory.path()).unwrap();
    project.git_stage(Path::new("-A")).unwrap();
    assert_eq!(staged(directory.path()), "-A\n");
}

#[test]
fn integration_a_wildcard_path_stages_only_itself() {
    // Taken as a pattern, `*.rs` would stage every changed Rust file.
    let directory = repository();
    fs::write(directory.path().join("example.rs"), "after\n").unwrap();
    // Windows can't name a file `*.rs`, so there the file is missing and nothing is staged.
    let star = directory.path().join("*.rs");
    let made = fs::write(&star, "star\n").is_ok();
    let project = Project::open(directory.path()).unwrap();
    let result = project.git_stage(Path::new("*.rs"));
    let expected = if made { "*.rs\n" } else { "" };
    assert_eq!(result.is_ok(), made, "{result:?}");
    assert_eq!(staged(directory.path()), expected);
}

#[test]
fn integration_outside_git_staging_fails() {
    let directory = TempDir::new().unwrap();
    fs::write(directory.path().join("plain.rs"), "plain\n").unwrap();
    let project = Project::open(directory.path()).unwrap();
    let staged = project.git_stage(Path::new("plain.rs"));
    assert!(matches!(staged, Err(ProjectError::Git(_))), "{staged:?}");
}

#[test]
fn integration_a_filter_from_the_repositorys_config_refuses_staging() {
    let directory = repository();
    let root = directory.path();
    fs::write(root.join(".gitattributes"), "*.txt filter=own\n").unwrap();
    git(
        root,
        &[
            "config",
            "--local",
            "filter.own.clean",
            "echo ran > ran-clean; cat",
        ],
    );
    fs::write(root.join("one.txt"), "after\n").unwrap();
    let project = Project::open(root).unwrap();
    let staged_now = project.git_stage(Path::new("one.txt"));
    assert!(
        matches!(staged_now, Err(ProjectError::Git(message)) if message.to_string().contains("filter"))
    );
    assert_eq!(staged(root), "");
    assert!(!root.join("ran-clean").exists());
}

#[test]
fn integration_a_path_outside_the_project_is_refused() {
    let directory = repository();
    let project = Project::open(directory.path()).unwrap();
    let staged = project.git_stage(Path::new("../outside.rs"));
    assert!(matches!(staged, Err(ProjectError::InvalidPath)));
}
