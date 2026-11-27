// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/26 22:08:50.225322
//+ Revised: 	2026/11/26 22:18:26.109267
// -----------------------------------------------------------------------------

//! A change refused for unsaved edits or a save on its way (another file, closing, a reload):
//! said by the group that refused it, and taken back by that group once neither is left.

use super::fixture::{Opened, edit, opened};
use crate::editor::TextEditor;
use gpui::{Entity, TestAppContext};

#[gpui::test]
fn regression_a_refusal_over_unsaved_edits_goes_once_they_are_undone(cx: &mut TestAppContext) {
    // "Save the edited file…" stayed after the edits were gone.
    let opened = opened(cx, "before");
    let editor = edit(&opened, cx);
    opened
        .code
        .update(cx, |code, cx| code.select_file("other.rs".into(), cx));
    assert!(opened.banner(cx).is_some(), "refused");
    editor.update(cx, |editor, cx| editor.undo(cx));
    assert_eq!(opened.banner(cx), None);
}

#[gpui::test]
fn regression_a_refusal_over_unsaved_edits_goes_once_they_are_saved(cx: &mut TestAppContext) {
    let opened = opened(cx, "before");
    edit(&opened, cx);
    opened.code.update(cx, |code, cx| code.close_file(cx));
    assert!(opened.banner(cx).is_some(), "refused");
    let saved = opened.written("edited");
    opened
        .code
        .update(cx, |code, cx| code.file_saved(Ok(saved), cx));
    assert_eq!(opened.banner(cx), None);
}

#[gpui::test]
fn regression_a_clean_editor_leaves_another_groups_refusal(cx: &mut TestAppContext) {
    // Any notice of a clean editor took the text off the banner, though the other group's edits
    // still held its change back.
    let opened = opened(cx, "before");
    let refused = crate::code_view::files::SELECT_REFUSED;
    opened
        .shared
        .update(cx, |shared, cx| shared.fail(refused, cx));
    let editor = opened
        .code
        .read_with(cx, |code, _| code.editor.clone().unwrap());
    editor.update(cx, |_, cx| cx.notify());
    assert_eq!(opened.banner(cx).as_deref(), Some(refused));
}

#[gpui::test]
fn regression_a_file_found_unchanged_leaves_another_groups_refused_reload(cx: &mut TestAppContext) {
    let opened = opened(cx, "before");
    let refused = crate::code_view::file_io::RELOAD_REFUSED;
    opened
        .shared
        .update(cx, |shared, cx| shared.fail(refused, cx));
    opened.observe(Ok(opened.written("before")), cx);
    assert_eq!(opened.banner(cx).as_deref(), Some(refused));
}

/// `main.rs` edited, with a save on its way and the choice of another file refused for it.
fn refused_while_saving(cx: &mut TestAppContext) -> (Opened, Entity<TextEditor>) {
    let opened = opened(cx, "before");
    let editor = edit(&opened, cx);
    editor.update(cx, |editor, _| editor.saving = true);
    opened
        .code
        .update(cx, |code, cx| code.select_file("other.rs".into(), cx));
    (opened, editor)
}

const REFUSED: &str = crate::code_view::files::SELECT_REFUSED;

#[gpui::test]
fn regression_a_refusal_stays_when_a_save_ends_under_newer_edits(cx: &mut TestAppContext) {
    // The save's end took it back, though what was typed meanwhile still held the change.
    let (opened, editor) = refused_while_saving(cx);
    editor.update(cx, |editor, cx| editor.replace(0..0, "more ", cx));
    let saved = opened.written("edited");
    opened
        .code
        .update(cx, |code, cx| code.file_saved(Ok(saved), cx));
    assert_eq!(opened.banner(cx).as_deref(), Some(REFUSED));
}

#[gpui::test]
fn regression_a_refusal_stays_while_the_save_runs_after_an_undo(cx: &mut TestAppContext) {
    // A check finding the file as the editor holds it took it back with the save still running.
    let (opened, editor) = refused_while_saving(cx);
    editor.update(cx, |editor, cx| editor.undo(cx));
    opened.observe(Ok(opened.written("before")), cx);
    assert_eq!(opened.banner(cx).as_deref(), Some(REFUSED));
}

#[gpui::test]
fn regression_a_refusal_stays_while_a_reload_is_on_its_way(cx: &mut TestAppContext) {
    // The reload's start took it back, and a reload that then failed left the edits unsaid.
    let opened = opened(cx, "before");
    edit(&opened, cx);
    opened
        .code
        .update(cx, |code, cx| code.select_file("other.rs".into(), cx));
    opened.start_workers(cx);
    opened.code.update(cx, |code, cx| code.reload_editor(cx));
    opened.stop_workers(cx);
    assert_eq!(opened.banner(cx).as_deref(), Some(REFUSED));
}

#[gpui::test]
fn regression_a_refused_reload_leaves_the_refusal_already_said(cx: &mut TestAppContext) {
    // The reload's refusal took the place of the first in the view's memory only, so undoing the
    // edits left "Save the edited file…" on a clean file.
    let opened = opened(cx, "before");
    let editor = edit(&opened, cx);
    opened
        .code
        .update(cx, |code, cx| code.select_file("other.rs".into(), cx));
    opened.code.update(cx, |code, cx| code.reload_editor(cx));
    assert_eq!(opened.banner(cx).as_deref(), Some(REFUSED));
    editor.update(cx, |editor, cx| editor.undo(cx));
    assert_eq!(opened.banner(cx), None);
}
