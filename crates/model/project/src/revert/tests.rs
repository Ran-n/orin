/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 01:24:46.703235
+ Revised: 	2026/12/02 16:35:25.796531
*/

//! Undoing an agent's edits: which are undone, which refused, and that a refusal writes nothing.

use super::*;
use proptest::prelude::*;
use std::fs;

fn edit(old_text: &str, new_text: &str) -> Edit {
    Edit {
        old_text: old_text.into(),
        new_text: new_text.into(),
        shortened: false,
    }
}

fn text(reversed: Result<Reversed, RevertError>) -> String {
    match reversed {
        Ok(Reversed::Text(text)) => text,
        other => panic!("expected text, got {other:?}"),
    }
}

#[test]
fn unit_one_edit_is_undone_and_the_rest_of_the_file_kept() {
    let file = "fn main() {\n    run(2);\n}\n// mine\n";
    let undone = reversed(file, &[edit("run(1);", "run(2);")]);
    assert_eq!(text(undone), "fn main() {\n    run(1);\n}\n// mine\n");
}

#[test]
fn unit_two_edits_are_undone_newest_first() {
    // The second edit changed what the first wrote, so only newest first finds it.
    let edits = [edit("a = 1", "a = 2"), edit("a = 2", "a = 3")];
    assert_eq!(text(reversed("let a = 3;\n", &edits)), "let a = 1;\n");
}

#[test]
fn unit_text_found_twice_is_refused() {
    let undone = reversed("x\nx\n", &[edit("y", "x")]);
    assert!(matches!(undone, Err(RevertError::FoundTwice)));
}

#[test]
fn unit_overlapping_text_counts_as_found_twice() {
    let undone = reversed("aaa", &[edit("b", "aa")]);
    assert!(matches!(undone, Err(RevertError::FoundTwice)));
}

#[test]
fn unit_text_gone_is_refused() {
    let undone = reversed("changed by hand\n", &[edit("old", "new")]);
    assert!(matches!(undone, Err(RevertError::NotFound)));
}

#[test]
fn unit_a_shortened_edit_is_refused() {
    let mut cut = edit("old", "new");
    cut.shortened = true;
    let undone = reversed("new\n", &[edit("a", "b"), cut]);
    assert!(matches!(undone, Err(RevertError::Shortened)));
}

#[test]
fn unit_a_created_file_is_deleted() {
    let created = reversed("hello\n", &[edit("", "hello\n")]);
    assert_eq!(created.unwrap(), Reversed::Deleted);
}

#[test]
fn unit_a_created_file_edited_again_is_still_deleted() {
    let edits = [edit("", "hello\n"), edit("hello", "goodbye")];
    assert_eq!(reversed("goodbye\n", &edits).unwrap(), Reversed::Deleted);
}

#[test]
fn unit_an_edit_that_only_appended_is_undone() {
    // A whole-file write: what was there before and after.
    let undone = reversed("one\ntwo\n", &[edit("one\n", "one\ntwo\n")]);
    assert_eq!(text(undone), "one\n");
}

#[test]
fn unit_an_edit_that_removed_text_is_refused() {
    // Nothing is left to find where the removed text was.
    let undone = reversed("kept\n", &[edit("gone\n", "")]);
    assert!(matches!(undone, Err(RevertError::FoundTwice)));
}

#[test]
fn unit_no_edits_is_refused() {
    assert!(matches!(reversed("x", &[]), Err(RevertError::NoEdits)));
}

#[test]
fn unit_an_edit_reported_with_line_feeds_is_found_in_a_windows_file() {
    let undone = reversed("a\r\nnew\r\nb\r\n", &[edit("old\nline\n", "new\n")]);
    assert_eq!(text(undone), "a\r\nold\r\nline\r\nb\r\n");
}

#[test]
fn unit_text_with_multibyte_letters_is_undone() {
    let undone = reversed("ñañaña", &[edit("x", "aña")]);
    assert!(matches!(undone, Err(RevertError::FoundTwice)));
    assert_eq!(text(reversed("café ñ", &[edit("tea", "café")])), "tea ñ");
}

#[test]
fn integration_reverting_writes_the_file_and_removes_a_created_one() {
    let directory = tempfile::tempdir().unwrap();
    fs::write(directory.path().join("app.rs"), "mine\nnew\n").unwrap();
    fs::write(directory.path().join("made.rs"), "made\n").unwrap();
    let project = Project::open(directory.path()).unwrap();
    let undone = project.revert_edits(Path::new("app.rs"), &[edit("old", "new")]);
    assert_eq!(undone.unwrap(), Reversed::Text("mine\nold\n".into()));
    assert_eq!(
        fs::read_to_string(directory.path().join("app.rs")).unwrap(),
        "mine\nold\n"
    );
    let undone = project.revert_edits(Path::new("made.rs"), &[edit("", "made\n")]);
    assert_eq!(undone.unwrap(), Reversed::Deleted);
    assert!(!directory.path().join("made.rs").exists());
}

#[test]
fn integration_a_refused_undo_writes_nothing() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("app.rs");
    fs::write(&path, "first\nsecond\n").unwrap();
    let project = Project::open(directory.path()).unwrap();
    // The newest edit can be undone, the oldest can't: nothing may be written.
    let edits = [edit("zero", "missing"), edit("one", "second")];
    let undone = project.revert_edits(Path::new("app.rs"), &edits);
    assert!(undone.is_err_and(|error| error.is_refusal()));
    assert_eq!(fs::read_to_string(&path).unwrap(), "first\nsecond\n");
}

#[test]
fn integration_a_byte_order_mark_stays() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("app.rs");
    fs::write(&path, b"\xEF\xBB\xBFnew\n").unwrap();
    let project = Project::open(directory.path()).unwrap();
    project
        .revert_edits(Path::new("app.rs"), &[edit("old", "new")])
        .unwrap();
    assert_eq!(fs::read(&path).unwrap(), b"\xEF\xBB\xBFold\n");
}

#[test]
fn integration_a_path_outside_the_project_is_refused() {
    let directory = tempfile::tempdir().unwrap();
    let project = Project::open(directory.path()).unwrap();
    let undone = project.revert_edits(Path::new("../outside.rs"), &[edit("a", "b")]);
    assert!(matches!(
        undone,
        Err(RevertError::Project(ProjectError::InvalidPath))
    ));
}

#[test]
fn unit_one_edit_undone_says_which_lines_it_put_back() {
    let file = "one\ntwo\nNEW\nfour\n";
    let undone = undone_edit(file, &edit("three\nthree and a half\n", "NEW\n")).unwrap();
    assert_eq!(
        undone.reversed,
        Reversed::Text("one\ntwo\nthree\nthree and a half\nfour\n".into())
    );
    assert_eq!(undone.lines, Some(3..=4));
}

#[test]
fn unit_a_one_line_edit_takes_one_line() {
    let undone = undone_edit("a\nb = 2;\n", &edit("b = 1;", "b = 2;")).unwrap();
    assert_eq!(undone.lines, Some(2..=2));
}

#[test]
fn unit_an_added_line_undone_points_at_where_it_was() {
    let undone = undone_edit("fn main() {}\n// added\n", &edit("", "// added\n")).unwrap();
    assert_eq!(undone.reversed, Reversed::Text("fn main() {}\n".into()));
    assert_eq!(undone.lines, Some(2..=2));
}

#[test]
fn unit_lines_are_counted_in_a_windows_file() {
    let undone = undone_edit("a\r\nnew\r\nb\r\n", &edit("old\nline\n", "new\n")).unwrap();
    assert_eq!(undone.lines, Some(2..=3));
}

#[test]
fn unit_a_created_file_undone_has_no_lines() {
    let undone = undone_edit("made\n", &edit("", "made\n")).unwrap();
    assert_eq!(undone.reversed, Reversed::Deleted);
    assert_eq!(undone.lines, None);
}

#[test]
fn integration_undoing_one_edit_keeps_the_agents_other_edits() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("app.rs");
    fs::write(&path, "fn main() {}\n// first\n// second\n").unwrap();
    let project = Project::open(directory.path()).unwrap();
    let undone = project
        .revert_edit(Path::new("app.rs"), &edit("", "// first\n"))
        .unwrap();
    assert_eq!(undone.lines, Some(2..=2));
    assert_eq!(
        fs::read_to_string(&path).unwrap(),
        "fn main() {}\n// second\n"
    );
}

#[test]
fn integration_a_refused_single_undo_writes_nothing() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("app.rs");
    fs::write(&path, "x\nx\n").unwrap();
    let project = Project::open(directory.path()).unwrap();
    let undone = project.revert_edit(Path::new("app.rs"), &edit("y", "x"));
    assert!(matches!(undone, Err(RevertError::FoundTwice)));
    assert_eq!(fs::read_to_string(&path).unwrap(), "x\nx\n");
}

proptest! {
    #[test]
    fn property_an_edit_made_then_undone_gives_back_the_file(
        before in "[a-z\n]{0,40}",
        old in "[A-Z]{1,8}",
        new in "[0-9]{1,8}",
        after in "[a-z\n]{0,40}",
    ) {
        // Applying an edit the way an agent would, then undoing it, must give the original back.
        let original = format!("{before}{old}{after}");
        let edited = format!("{before}{new}{after}");
        let undone = reversed(&edited, &[edit(&old, &new)]).unwrap();
        prop_assert_eq!(undone, Reversed::Text(original));
    }
}
