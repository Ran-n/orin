// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/25 19:01:20.465393
//+ Revised: 	2026/11/25 19:51:04.571305
// -----------------------------------------------------------------------------

//! The open file read again by hand: what its editor holds stays.

use super::fixture::{Opened, opened};
use crate::editor::TextEditor;
use gpui::{Entity, TestAppContext};

fn editor(opened: &Opened, cx: &mut TestAppContext) -> Entity<TextEditor> {
    let editor = opened.code.read_with(cx, |code, _| code.editor.clone());
    editor.expect("the open file's editor")
}

fn text(editor: &Entity<TextEditor>, cx: &mut TestAppContext) -> String {
    editor.read_with(cx, |editor, _| editor.buffer().text().to_owned())
}

#[gpui::test]
fn regression_text_typed_while_a_read_is_queued_is_kept(cx: &mut TestAppContext) {
    // Unsaved edits held the file only when the read was asked for: its answer opened another
    // editor over what was typed since, with no undo and no recovery copy.
    let opened = opened(cx, "before");
    let before = editor(&opened, cx);
    let read = opened.written("before");
    opened.start_workers(cx);
    opened.code.update(cx, |code, cx| {
        code.load_selected_file(cx);
        before.update(cx, |editor, cx| editor.replace(0..6, "edited", cx));
        code.file_loaded(Ok(read), cx);
    });
    opened.stop_workers(cx);
    let after = editor(&opened, cx);
    assert_eq!(after, before, "the same editor");
    assert_eq!(text(&after, cx), "edited");
}

#[gpui::test]
fn regression_a_file_read_again_takes_its_new_text_in_place(cx: &mut TestAppContext) {
    // Another editor was opened: what could be undone, the find bar and the keyboard were lost.
    let opened = opened(cx, "before");
    let before = editor(&opened, cx);
    let read = opened.written("after");
    opened
        .code
        .update(cx, |code, cx| code.file_loaded(Ok(read), cx));
    let after = editor(&opened, cx);
    assert_eq!(after, before, "the same editor");
    assert_eq!(text(&after, cx), "after");
}

#[gpui::test]
fn regression_a_read_held_by_the_edits_leaves_a_reload_on_its_way(cx: &mut TestAppContext) {
    // The read that the edits held forgot the reload, whose answer then opened another editor: the
    // edits were gone instead of one Ctrl+Z away.
    let opened = opened(cx, "before");
    let editing = editor(&opened, cx);
    editing.update(cx, |editor, cx| editor.replace(0..6, "edited", cx));
    let read = opened.written("on disk");
    opened.start_workers(cx);
    opened.code.update(cx, |code, cx| {
        code.request_reload(cx);
        code.load_selected_file(cx);
        code.file_loaded(Ok(read), cx);
    });
    opened.stop_workers(cx);
    let after = editor(&opened, cx);
    assert_eq!(text(&after, cx), "on disk", "reloaded");
    after.update(cx, |editor, cx| editor.undo(cx));
    assert_eq!(text(&after, cx), "edited");
}
