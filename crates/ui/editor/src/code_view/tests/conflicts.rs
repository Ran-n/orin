/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/26 21:40:56.353137
+ Revised: 	2026/12/27 03:40:23.870327
*/

//! The warning that the file changed on disk under unsaved edits: said again once whatever took
//! its place in the banner is over, never over another part's message, and gone with its editor.

use super::fixture::{edit, missing, opened};
use crate::project_errors::EXTERNAL_CHANGE;
use gpui::TestAppContext;
use orin_i18n::{Language, set_current, within};
use orin_project::ProjectError;

#[gpui::test]
fn regression_a_reload_that_fails_says_why_then_the_conflict_again(cx: &mut TestAppContext) {
    // The warning went as the reload started, and nothing said it again once the read failed.
    let opened = opened(cx, "before");
    edit(&opened, cx);
    let changed = opened.written("after");
    opened.observe(Ok(changed.clone()), cx);
    assert_eq!(opened.banner(cx).as_deref(), Some(EXTERNAL_CHANGE.text()));
    opened.start_workers(cx);
    opened.code.update(cx, |code, cx| {
        code.reload_editor(cx);
        code.file_loaded(Err(ProjectError::Binary), cx);
    });
    opened.stop_workers(cx);
    let said = opened.banner(cx).unwrap_or_default();
    assert_ne!(said, EXTERNAL_CHANGE.text(), "why the reload failed");
    opened.observe(Ok(changed), cx);
    assert_eq!(opened.banner(cx).as_deref(), Some(EXTERNAL_CHANGE.text()));
}

#[gpui::test]
fn regression_undoing_edits_under_a_conflict_keeps_it_said_and_their_redo(cx: &mut TestAppContext) {
    // The disk text was taken in at once, and with it the redo of the edits went.
    let opened = opened(cx, "before");
    let editor = edit(&opened, cx);
    opened.observe(Ok(opened.written("after")), cx);
    editor.update(cx, |editor, cx| editor.undo(cx));
    cx.run_until_parked();
    assert_eq!(opened.banner(cx).as_deref(), Some(EXTERNAL_CHANGE.text()));
    editor.update(cx, |editor, cx| editor.redo(cx));
    let text = editor.read_with(cx, |editor, _| editor.buffer().text().to_owned());
    assert_eq!(text, "edited");
}

#[gpui::test]
fn regression_a_conflict_is_said_again_once_the_file_is_readable(cx: &mut TestAppContext) {
    // A moment unreadable (an atomic save, a checkout), its banner took the conflict's for good.
    let opened = opened(cx, "before");
    edit(&opened, cx);
    let changed = opened.written("after");
    opened.observe(Ok(changed.clone()), cx);
    opened.observe(Err(missing()), cx);
    assert_ne!(opened.banner(cx).as_deref(), Some(EXTERNAL_CHANGE.text()));
    opened.observe(Ok(changed), cx);
    assert_eq!(opened.banner(cx).as_deref(), Some(EXTERNAL_CHANGE.text()));
}

#[gpui::test]
fn regression_a_conflict_is_said_again_after_a_failed_save_took_its_banner(
    cx: &mut TestAppContext,
) {
    // Only an unreadable file or a failed reload brought it back; a failed save hid it for good.
    let opened = opened(cx, "before");
    edit(&opened, cx);
    let changed = opened.written("after");
    opened.observe(Ok(changed.clone()), cx);
    opened.code.update(cx, |code, cx| {
        code.file_saved(Err(ProjectError::Binary), cx)
    });
    assert_ne!(opened.banner(cx).as_deref(), Some(EXTERNAL_CHANGE.text()));
    opened.observe(Ok(changed), cx);
    assert_eq!(opened.banner(cx).as_deref(), Some(EXTERNAL_CHANGE.text()));
}

#[gpui::test]
fn regression_a_dismissed_conflict_stays_away_after_a_failed_reload(cx: &mut TestAppContext) {
    // The failed reload marked it to be said again, though nothing showed it any more.
    let opened = opened(cx, "before");
    edit(&opened, cx);
    let changed = opened.written("after");
    opened.observe(Ok(changed.clone()), cx);
    opened.dismiss(cx);
    opened.start_workers(cx);
    opened.code.update(cx, |code, cx| {
        code.reload_editor(cx);
        code.file_loaded(Err(ProjectError::Binary), cx);
    });
    opened.stop_workers(cx);
    opened.observe(Ok(changed), cx);
    assert_ne!(opened.banner(cx).as_deref(), Some(EXTERNAL_CHANGE.text()));
}

#[gpui::test]
fn regression_a_conflict_goes_with_its_editor_when_another_file_is_chosen(cx: &mut TestAppContext) {
    // With the edits undone the file could be left, and the banner stayed for an editor gone.
    let opened = opened(cx, "before");
    let editor = edit(&opened, cx);
    opened.observe(Ok(opened.written("after")), cx);
    editor.update(cx, |editor, cx| editor.undo(cx));
    opened
        .code
        .update(cx, |code, cx| code.select_file("other.rs".into(), cx));
    assert_eq!(opened.banner(cx), None);
}

#[gpui::test]
fn regression_a_conflict_another_part_of_the_window_covered_is_said_again(cx: &mut TestAppContext) {
    // Only the code view's own messages marked it; a held quit's, once dismissed, hid it for good.
    let opened = opened(cx, "before");
    edit(&opened, cx);
    let changed = opened.written("after");
    opened.observe(Ok(changed.clone()), cx);
    opened
        .shared
        .update(cx, |shared, cx| shared.fail("Quitting is held.", cx));
    opened.observe(Ok(changed.clone()), cx);
    assert_eq!(opened.banner(cx).as_deref(), Some("Quitting is held."));
    opened.dismiss(cx);
    opened.observe(Ok(changed), cx);
    assert_eq!(opened.banner(cx).as_deref(), Some(EXTERNAL_CHANGE.text()));
}

#[gpui::test]
fn regression_a_save_refused_for_a_change_on_disk_stays_said_after_undo(cx: &mut TestAppContext) {
    // It counted as a failed save, which undoing the edits takes back.
    let opened = opened(cx, "before");
    let editor = edit(&opened, cx);
    opened.code.update(cx, |code, cx| {
        code.file_saved(Err(ProjectError::Conflict), cx)
    });
    assert_eq!(opened.banner(cx).as_deref(), Some(EXTERNAL_CHANGE.text()));
    editor.update(cx, |editor, cx| editor.undo(cx));
    assert_eq!(opened.banner(cx).as_deref(), Some(EXTERNAL_CHANGE.text()));
}

#[gpui::test]
fn regression_a_conflict_said_again_leaves_another_parts_message(cx: &mut TestAppContext) {
    // Another group's conflict ending said this one over whatever showed, a held quit's offer too.
    let opened = opened(cx, "before");
    edit(&opened, cx);
    opened.observe(Ok(opened.written("after")), cx);
    opened
        .shared
        .update(cx, |shared, cx| shared.fail("Quitting is held.", cx));
    opened.code.update(cx, |code, cx| code.repeat_conflict(cx));
    assert_eq!(opened.banner(cx).as_deref(), Some("Quitting is held."));
}

#[gpui::test]
fn regression_a_save_refused_for_a_change_goes_once_a_reload_takes_the_disk_text(
    cx: &mut TestAppContext,
) {
    // The reload dropped the editor's mark before the view looked for it, so the warning stayed.
    let opened = opened(cx, "before");
    edit(&opened, cx);
    opened.code.update(cx, |code, cx| {
        code.file_saved(Err(ProjectError::Conflict), cx)
    });
    let disk = opened.written("after");
    opened.start_workers(cx);
    opened.code.update(cx, |code, cx| {
        code.reload_editor(cx);
        code.file_loaded(Ok(disk), cx);
    });
    opened.stop_workers(cx);
    assert_eq!(opened.banner(cx), None);
}

#[gpui::test]
fn regression_a_save_refused_for_a_change_goes_once_a_save_succeeds(cx: &mut TestAppContext) {
    let opened = opened(cx, "before");
    edit(&opened, cx);
    opened.code.update(cx, |code, cx| {
        code.file_saved(Err(ProjectError::Conflict), cx)
    });
    let saved = opened.written("edited");
    opened
        .code
        .update(cx, |code, cx| code.file_saved(Ok(saved), cx));
    assert_eq!(opened.banner(cx), None);
}

#[gpui::test]
fn regression_a_conflict_said_in_another_language_is_taken_back(cx: &mut TestAppContext) {
    // The banner was compared with the words of the language in use, so it stayed for good.
    within(Language::English, || {
        let opened = opened(cx, "before");
        let editor = edit(&opened, cx);
        opened.observe(Ok(opened.written("after")), cx);
        assert_eq!(opened.banner(cx).as_deref(), Some(EXTERNAL_CHANGE.text()));
        set_current(Language::Galician);
        editor.update(cx, |editor, cx| editor.undo(cx));
        cx.run_until_parked();
        opened.observe(Ok(opened.written("before")), cx);
        assert_eq!(opened.banner(cx), None);
    });
}
