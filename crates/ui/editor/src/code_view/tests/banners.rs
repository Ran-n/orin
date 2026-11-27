// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/26 20:44:12.876543
//+ Revised: 	2026/11/26 22:30:44.398684
// -----------------------------------------------------------------------------

//! What the banner says of the open file, taken back once that is over (a file no longer shown,
//! edits undone, a refused read, a closed folder), and said again once what covered it is over.

use super::fixture::{chosen, edit, missing, opened};
use crate::project_errors::{EXTERNAL_CHANGE, project_error_message, save_error_message};
use gpui::TestAppContext;
use orin_project::ProjectError;

#[gpui::test]
fn regression_a_file_that_couldnt_be_read_is_not_said_once_another_is_read(
    cx: &mut TestAppContext,
) {
    // The banner stayed for the file before until the folder next changed.
    let opened = opened(cx, "before");
    opened.observe(Err(missing()), cx);
    assert!(opened.banner(cx).is_some(), "said");
    opened.start_workers(cx);
    opened
        .code
        .update(cx, |code, cx| code.select_file("other.rs".into(), cx));
    opened.stop_workers(cx);
    assert_eq!(opened.banner(cx), None);
}

#[gpui::test]
fn regression_a_file_that_couldnt_be_read_is_not_said_once_it_is_closed(cx: &mut TestAppContext) {
    let opened = opened(cx, "before");
    opened.observe(Err(missing()), cx);
    assert!(opened.banner(cx).is_some(), "said");
    opened.code.update(cx, |code, cx| code.close_file(cx));
    assert_eq!(opened.banner(cx), None);
}

#[gpui::test]
fn regression_a_failed_save_is_not_said_once_its_edits_are_undone(cx: &mut TestAppContext) {
    // Back at the file's text, the banner still said the edits were kept unsaved.
    let opened = opened(cx, "before");
    let editor = edit(&opened, cx);
    opened.code.update(cx, |code, cx| {
        code.file_saved(Err(ProjectError::Binary), cx)
    });
    assert!(opened.banner(cx).is_some(), "said");
    editor.update(cx, |editor, cx| editor.undo(cx));
    cx.run_until_parked();
    assert_eq!(opened.banner(cx), None);
}

#[gpui::test]
fn regression_a_reload_leaves_what_the_view_did_not_say(cx: &mut TestAppContext) {
    // A reload cleared the whole banner: another group's conflict went, never to be said again.
    let opened = opened(cx, "before");
    opened
        .shared
        .update(cx, |shared, cx| shared.fail(EXTERNAL_CHANGE, cx));
    opened.start_workers(cx);
    opened.code.update(cx, |code, cx| code.reload_editor(cx));
    opened.stop_workers(cx);
    assert_eq!(opened.banner(cx).as_deref(), Some(EXTERNAL_CHANGE));
}

#[gpui::test]
fn regression_a_reload_takes_back_why_the_last_reload_failed(cx: &mut TestAppContext) {
    let opened = opened(cx, "before");
    opened.start_workers(cx);
    opened.code.update(cx, |code, cx| {
        code.reload_editor(cx);
        code.file_loaded(Err(ProjectError::Binary), cx);
    });
    assert!(opened.banner(cx).is_some());
    opened.code.update(cx, |code, cx| code.reload_editor(cx));
    opened.stop_workers(cx);
    assert_eq!(opened.banner(cx), None);
}

#[gpui::test]
fn regression_a_closed_folder_takes_its_unreadable_file_off_the_banner(cx: &mut TestAppContext) {
    // Only a refused reload went; the file the folder held stayed said unreadable.
    let opened = opened(cx, "before");
    opened.observe(Err(missing()), cx);
    assert!(opened.banner(cx).is_some());
    opened.code.update(cx, |code, cx| code.forget(cx));
    assert_eq!(opened.banner(cx), None);
}

#[gpui::test]
fn regression_choosing_another_file_turns_away_a_late_check_of_the_last(cx: &mut TestAppContext) {
    // Its document stayed current until the new file's text came, so an answer about the file
    // left was taken as one about the file chosen.
    let opened = opened(cx, "before");
    let before = opened
        .code
        .read_with(cx, |code, _| code.showing.document_generation);
    opened
        .code
        .update(cx, |code, cx| code.select_file("other.rs".into(), cx));
    let after = opened
        .code
        .read_with(cx, |code, _| code.showing.document_generation);
    assert_ne!(before, after);
}

#[gpui::test]
fn regression_why_a_file_cant_be_read_comes_back_once_what_covered_it_is_over(
    cx: &mut TestAppContext,
) {
    // The next check found it known and said nothing, so the banner stayed empty.
    let opened = opened(cx, "before");
    opened.start_workers(cx);
    opened.code.update(cx, |code, cx| {
        code.reload_editor(cx);
        code.file_loaded(Err(ProjectError::Binary), cx);
    });
    opened.stop_workers(cx);
    opened
        .shared
        .update(cx, |shared, cx| shared.fail("Something else.", cx));
    opened.dismiss(cx);
    opened.observe(Err(ProjectError::Binary), cx);
    let said = project_error_message(&ProjectError::Binary);
    assert_eq!(opened.banner(cx).as_deref(), Some(said));
}

#[gpui::test]
fn regression_a_failed_save_stays_said_until_a_reload_brings_the_text(cx: &mut TestAppContext) {
    // It went as the reload started, so a reload that then failed left no word of the edits unsaved.
    let opened = opened(cx, "before");
    edit(&opened, cx);
    opened.code.update(cx, |code, cx| {
        code.file_saved(Err(ProjectError::Binary), cx)
    });
    opened.start_workers(cx);
    opened.code.update(cx, |code, cx| code.reload_editor(cx));
    opened.stop_workers(cx);
    let failed = save_error_message(&ProjectError::Binary);
    assert_eq!(opened.banner(cx).as_deref(), Some(failed));
    let kept = opened
        .code
        .read_with(cx, |code, _| code.showing.failed_save);
    assert_eq!(kept, Some(failed));
}

#[gpui::test]
fn regression_closing_a_file_that_couldnt_be_shown_takes_back_why(cx: &mut TestAppContext) {
    // Only a check's message went; a read's stayed for a file no longer open.
    let opened = chosen(cx);
    opened.code.update(cx, |code, cx| {
        code.file_loaded(Err(ProjectError::Binary), cx)
    });
    assert!(opened.banner(cx).is_some(), "said");
    opened.code.update(cx, |code, cx| code.close_file(cx));
    assert_eq!(opened.banner(cx), None);
}

#[gpui::test]
fn regression_a_refused_read_gives_way_to_why_the_file_cant_be_read(cx: &mut TestAppContext) {
    // "The workspace is busy" stayed in place of the file, under a banner saying it was gone.
    let opened = opened(cx, "before");
    opened
        .code
        .update(cx, |code, cx| code.select_file("other.rs".into(), cx));
    opened.observe(Err(missing()), cx);
    let content = opened
        .code
        .read_with(cx, |code, _| code.content.to_string());
    assert!(!content.contains("busy"), "{content}");
}

#[gpui::test]
fn regression_a_refused_read_takes_back_why_the_file_before_couldnt_be_shown(
    cx: &mut TestAppContext,
) {
    // The view said the workspace was busy, and the banner still named the file before.
    let opened = chosen(cx);
    opened.code.update(cx, |code, cx| {
        code.file_loaded(Err(ProjectError::Binary), cx)
    });
    assert!(opened.banner(cx).is_some(), "said");
    opened
        .code
        .update(cx, |code, cx| code.select_file("other.rs".into(), cx));
    assert_eq!(opened.banner(cx), None);
}
