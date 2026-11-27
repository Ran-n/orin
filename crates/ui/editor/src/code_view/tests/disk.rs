// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/25 16:28:21.458219
//+ Revised: 	2026/11/26 06:01:28.507398
// -----------------------------------------------------------------------------

//! The open file changed on disk: an editor without edits takes the text in place, and one with
//! edits keeps them.

use super::fixture::{Opened, opened};
use crate::{code_view::CodeView, editor::TextEditor, project_errors::EXTERNAL_CHANGE};
use gpui::{
    Context, Entity, IntoElement, Render, TestAppContext, VisualTestContext, Window, div,
    prelude::*,
};
use orin_project::Project;
use orin_settings::ViewerMode;
use std::path::Path;

/// Draws the code view alone in a window.
struct Host(Entity<CodeView>);

impl Render for Host {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().child(self.0.clone())
    }
}

#[gpui::test]
fn regression_an_agents_edit_keeps_the_editor_as_it_was(cx: &mut TestAppContext) {
    // A new editor was opened: the keyboard, what could be undone and the find bar were lost.
    let opened = opened(cx, "one two");
    let code = opened.code.clone();
    let window = cx.add_window(|_, _| Host(code));
    let cx = &mut VisualTestContext::from_window(*window, cx);
    let editor = opened.code.read_with(cx, |code, _| code.editor.clone());
    let editor = editor.unwrap();
    cx.update(|window, cx| window.focus(&editor.read(cx).focus));
    cx.run_until_parked();
    cx.simulate_keystrokes("ctrl-f");
    cx.update(|window, cx| {
        window.focus(&editor.read(cx).focus);
        editor.update(cx, |editor, cx| editor.select(4..7, cx));
    });
    opened.observe(Ok(opened.written("zero one two")), cx);
    cx.run_until_parked();
    let kept = opened.code.read_with(cx, |code, _| code.editor.clone());
    assert_eq!(kept.as_ref(), Some(&editor));
    cx.update(|window, cx| {
        editor.update(cx, |editor, cx| {
            assert!(editor.focus.is_focused(window), "the keyboard");
            assert!(editor.find.is_some(), "the find bar");
            assert_eq!(editor.buffer().text(), "zero one two");
            assert_eq!(editor.buffer().selection(), 9..12, "the selection");
            assert!(!editor.dirty());
            editor.undo(cx);
            assert_eq!(editor.buffer().text(), "one two", "what can be undone");
        });
    });
}

#[gpui::test]
fn regression_an_agents_edit_behind_a_diff_keeps_what_can_be_undone(cx: &mut TestAppContext) {
    let opened = opened(cx, "before");
    let changed = opened.written("after");
    opened.code.update(cx, |code, cx| {
        code.set_viewer_mode(ViewerMode::Unstaged, cx);
        let editor = code.editor.clone();
        code.observed_file(Ok(changed), cx);
        assert_eq!(code.editor, editor);
        let text = code.editor.as_ref().unwrap().read(cx).buffer().text();
        assert_eq!(text, "after");
    });
}

#[gpui::test]
fn component_an_agents_edit_under_unsaved_edits_is_a_conflict(cx: &mut TestAppContext) {
    let opened = opened(cx, "before");
    let changed = opened.written("after");
    opened.code.update(cx, |code, cx| {
        let editor = code.editor.clone().unwrap();
        editor.update(cx, |editor, cx| editor.replace(0..6, "edited", cx));
        code.observed_file(Ok(changed), cx);
        let editor = editor.read(cx);
        assert_eq!(editor.buffer().text(), "edited");
        assert!(editor.disk.conflict());
    });
    assert_eq!(opened.banner(cx).as_deref(), Some(EXTERNAL_CHANGE));
}

#[gpui::test]
fn regression_a_typed_byte_order_mark_is_no_change_on_disk(cx: &mut TestAppContext) {
    // The text alone was compared: saved with U+FEFF typed at its start, it reads back as a mark.
    let opened = opened(cx, "before");
    opened.code.update(cx, |code, cx| {
        let editor = code.editor.clone().unwrap();
        editor.update(cx, |editor, cx| editor.replace(0..0, "\u{feff}", cx));
    });
    let project = Project::open(opened.folder.path()).unwrap();
    let (original, text) = opened.code.read_with(cx, |code, cx| {
        let editor = code.editor.as_ref().unwrap().read(cx);
        let document = editor.document().unwrap();
        (
            document.original().clone(),
            document.buffer().text().to_owned(),
        )
    });
    let saved = project.save_file(&original, &text).unwrap();
    let read = project.read_file(Path::new("main.rs")).unwrap();
    assert_ne!(saved.text, read.text, "the same bytes, read otherwise");
    opened.code.update(cx, |code, cx| {
        code.file_saved(Ok(saved), cx);
        let editor = code.editor.clone().unwrap();
        let revision = editor.read(cx).buffer().revision();
        code.observed_file(Ok(read), cx);
        assert_eq!(code.editor.as_ref(), Some(&editor), "not read again");
        assert_eq!(editor.read(cx).buffer().revision(), revision);
    });
}

#[gpui::test]
fn regression_a_typed_byte_order_mark_written_again_is_no_edit(cx: &mut TestAppContext) {
    // The file read back without it became the original, so the text counted as edited and the
    // next save put a second mark in front.
    let opened = opened(cx, "before");
    let editor = opened.code.read_with(cx, |code, _| code.editor.clone());
    let editor = editor.unwrap();
    editor.update(cx, |editor, cx| editor.replace(0..0, "\u{feff}", cx));
    let project = Project::open(opened.folder.path()).unwrap();
    let (original, text) = editor.read_with(cx, |editor, _| {
        let document = editor.document().unwrap();
        let text = document.buffer().text().to_owned();
        (document.original().clone(), text)
    });
    let saved = project.save_file(&original, &text).unwrap();
    opened
        .code
        .update(cx, |code, cx| code.file_saved(Ok(saved), cx));
    let rewritten = opened.written(&text);
    opened.observe(Ok(rewritten), cx);
    let original = editor.read_with(cx, |editor, _| {
        assert!(!editor.dirty());
        editor.document().unwrap().original().clone()
    });
    let saved = project.save_file(&original, &format!("{text}!"));
    assert!(saved.is_ok(), "{saved:?}");
    let bytes = std::fs::read(opened.folder.path().join("main.rs")).unwrap();
    assert_eq!(bytes, format!("{text}!").into_bytes(), "one mark");
}

/// `main.rs` with unsaved edits.
fn edited(cx: &mut TestAppContext) -> (Opened, Entity<TextEditor>) {
    let opened = opened(cx, "before");
    let editor = opened.code.read_with(cx, |code, _| code.editor.clone());
    let editor = editor.unwrap();
    editor.update(cx, |editor, cx| editor.replace(0..6, "edited", cx));
    (opened, editor)
}

#[gpui::test]
fn regression_a_change_under_unsaved_edits_is_said_once(cx: &mut TestAppContext) {
    // The banner came back with every change in the folder, however often it was dismissed.
    let (opened, _) = edited(cx);
    let changed = opened.written("after");
    opened.observe(Ok(changed.clone()), cx);
    opened.dismiss(cx);
    opened.observe(Ok(changed), cx);
    assert_eq!(opened.banner(cx), None);
    let again = opened.written("after that");
    opened.observe(Ok(again), cx);
    assert_eq!(
        opened.banner(cx).as_deref(),
        Some(EXTERNAL_CHANGE),
        "another change is said"
    );
}

#[gpui::test]
fn regression_a_file_back_as_it_was_is_no_conflict_any_more(cx: &mut TestAppContext) {
    // Written back, it is as it was but at another time, so the conflict and its banner stayed and
    // Save was refused.
    let (opened, editor) = edited(cx);
    let changed = opened.written("after");
    opened.observe(Ok(changed), cx);
    let back = opened.written("before");
    opened.observe(Ok(back), cx);
    assert!(!editor.read_with(cx, |editor, _| editor.disk.conflict()));
    assert_eq!(opened.banner(cx), None);
    let project = Project::open(opened.folder.path()).unwrap();
    let original = editor.read_with(cx, |editor, _| {
        assert!(editor.dirty(), "the edits are kept");
        editor.document().unwrap().original().clone()
    });
    assert!(project.save_file(&original, "edited").is_ok());
    let changed = opened.written("after");
    opened.observe(Ok(changed), cx);
    assert!(opened.banner(cx).is_some(), "changed again");
}

#[gpui::test]
fn component_a_file_rewritten_as_it_was_leaves_an_unedited_one_alone(cx: &mut TestAppContext) {
    let opened = opened(cx, "before");
    let editor = opened.code.read_with(cx, |code, _| code.editor.clone());
    let editor = editor.unwrap();
    let revision = editor.read_with(cx, |editor, _| editor.buffer().revision());
    let rewritten = opened.written("before");
    opened.observe(Ok(rewritten.clone()), cx);
    editor.read_with(cx, |editor, _| {
        assert_eq!(editor.buffer().revision(), revision);
        assert!(editor.document().unwrap().original().is_same_as(&rewritten));
    });
}

#[gpui::test]
fn regression_a_conflict_ends_with_the_edits_it_was_about(cx: &mut TestAppContext) {
    // The banner went on saying the edits were kept once they were undone.
    let (opened, editor) = edited(cx);
    let changed = opened.written("after");
    opened.observe(Ok(changed.clone()), cx);
    editor.update(cx, |editor, cx| editor.undo(cx));
    opened.observe(Ok(changed), cx);
    editor.read_with(cx, |editor, _| {
        assert_eq!(editor.buffer().text(), "after");
        assert!(!editor.disk.conflict());
    });
    assert_eq!(opened.banner(cx), None);
}

#[gpui::test]
fn regression_a_reload_takes_back_the_conflict_it_settles(cx: &mut TestAppContext) {
    // Said while the reload was on its way, the banner outlived it.
    let (opened, _) = edited(cx);
    let changed = opened.written("after");
    opened.start_workers(cx);
    opened.code.update(cx, |code, cx| {
        code.request_reload(cx);
        code.observed_file(Ok(changed.clone()), cx);
        code.file_loaded(Ok(changed), cx);
    });
    opened.stop_workers(cx);
    assert_eq!(opened.banner(cx), None);
}

#[gpui::test]
fn regression_a_save_takes_back_the_conflict_it_settles(cx: &mut TestAppContext) {
    // The banner went on saying the edits were not saved.
    let (opened, editor) = edited(cx);
    let changed = opened.written("after");
    opened.observe(Ok(changed), cx);
    let saved = opened.written("edited");
    opened
        .code
        .update(cx, |code, cx| code.file_saved(Ok(saved), cx));
    assert!(!editor.read_with(cx, |editor, _| editor.dirty()));
    assert_eq!(opened.banner(cx), None);
}

#[gpui::test]
fn regression_a_save_on_its_way_is_no_change_under_the_edits(cx: &mut TestAppContext) {
    // What the save wrote was seen first and called a conflict, with the edits about to be saved.
    let (opened, editor) = edited(cx);
    editor.update(cx, |editor, _| editor.saving = true);
    opened.observe(Ok(opened.written("edited")), cx);
    assert!(!editor.read_with(cx, |editor, _| editor.disk.conflict()));
    assert_eq!(opened.banner(cx), None);
}
