/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 06:19:41.208475
+ Revised: 	2026/12/02 16:35:25.922603
*/

//! Which files Git tracks, and that undoing an agent's edits never removes one as created.

use super::*;
use orin_project::{Edit, RevertError};

/// An edit that reads as creating the file with `text`.
fn creating(text: &str) -> Edit {
    Edit {
        old_text: String::new(),
        new_text: text.into(),
        shortened: false,
    }
}

#[test]
fn integration_a_committed_or_staged_file_is_tracked_and_a_new_one_isnt() {
    let directory = repository();
    let root = directory.path();
    fs::write(root.join("staged.rs"), "staged\n").unwrap();
    git(root, &["add", "--", "staged.rs"]);
    fs::write(root.join("new.rs"), "new\n").unwrap();
    let project = Project::open(root).unwrap();
    assert!(project.git_tracks(Path::new("example.rs")).unwrap());
    assert!(project.git_tracks(Path::new("staged.rs")).unwrap());
    assert!(!project.git_tracks(Path::new("new.rs")).unwrap());
}

#[test]
fn integration_a_wildcard_name_is_taken_literally() {
    // As a pattern, `*.rs` would match the committed example.rs.
    let directory = repository();
    let project = Project::open(directory.path()).unwrap();
    // Windows can't name a file `*.rs`, so there the path is refused before Git is asked.
    let tracked = project.git_tracks(Path::new("*.rs"));
    assert!(!matches!(tracked, Ok(true)), "{tracked:?}");
}

#[test]
fn integration_outside_git_nothing_is_tracked() {
    let directory = TempDir::new().unwrap();
    fs::write(directory.path().join("plain.rs"), "plain\n").unwrap();
    let project = Project::open(directory.path()).unwrap();
    assert!(!project.git_tracks(Path::new("plain.rs")).unwrap());
}

#[test]
fn integration_a_tracked_file_reported_as_created_is_not_removed() {
    // An adapter reports a rewrite of a file as its creation until the write is done.
    let directory = repository();
    let path = directory.path().join("example.rs");
    fs::write(&path, "rewritten\n").unwrap();
    let project = Project::open(directory.path()).unwrap();
    let edit = creating("rewritten\n");
    let undone = project.revert_edits(Path::new("example.rs"), std::slice::from_ref(&edit));
    assert!(matches!(undone, Err(RevertError::Tracked)), "{undone:?}");
    let undone = project.revert_edit(Path::new("example.rs"), &edit);
    assert!(matches!(undone, Err(RevertError::Tracked)), "{undone:?}");
    assert_eq!(fs::read_to_string(&path).unwrap(), "rewritten\n");
}

#[test]
fn integration_an_untracked_file_the_agent_created_is_removed() {
    let directory = repository();
    let path = directory.path().join("made.rs");
    fs::write(&path, "made\n").unwrap();
    let project = Project::open(directory.path()).unwrap();
    let undone = project.revert_edit(Path::new("made.rs"), &creating("made\n"));
    assert!(undone.is_ok(), "{undone:?}");
    assert!(!path.exists());
}
