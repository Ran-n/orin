// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 22:27:50.283736
//+ Revised: 	2026/11/25 19:50:53.068286
// -----------------------------------------------------------------------------

//! Editing commands applied to a buffer: one undo step each, and refused when they don't fit.

use crate::{EditorBuffer, EditorError, LineDirection, TextEdit, move_lines, outdent_lines};

#[test]
fn unit_apply_is_one_undo_step_with_its_selection() {
    let mut buffer = EditorBuffer::new("a\nb\nc".into());
    buffer.set_selection(2..2).unwrap();
    buffer.replace_selection("x").unwrap();
    let edit = move_lines(buffer.text(), &buffer.selection(), LineDirection::Up).unwrap();
    buffer.apply(&edit).unwrap();
    assert_eq!(buffer.text(), "xb\na\nc");
    assert_eq!(buffer.selection(), 1..1);
    assert!(buffer.undo());
    assert_eq!(buffer.text(), "a\nxb\nc", "only the move is undone");
    assert_eq!(buffer.selection(), 3..3);
    assert!(buffer.redo());
    assert_eq!(buffer.text(), "xb\na\nc");
}

#[test]
fn unit_apply_refuses_a_selection_outside_the_new_text() {
    let mut buffer = EditorBuffer::new("ab".into());
    let edit = TextEdit::new(0..2, "", 0..5);
    assert_eq!(buffer.apply(&edit), Err(EditorError::InvalidRange));
    assert_eq!(buffer.text(), "ab");
}

/// A buffer with one undone edit, so there is something to redo.
fn undone(text: &str) -> EditorBuffer {
    let mut buffer = EditorBuffer::new(text.into());
    buffer.replace(0..0, "x").unwrap();
    assert!(buffer.undo());
    buffer
}

#[test]
fn regression_a_command_that_changes_nothing_keeps_redo() {
    // It was recorded as an edit: redo was lost and an undo step did nothing.
    let mut buffer = undone("plain");
    let revision = buffer.revision();
    let edit = outdent_lines(buffer.text(), &(2..2));
    buffer.apply(&edit).unwrap();
    assert!(buffer.can_redo() && !buffer.can_undo());
    assert_eq!(buffer.revision(), revision);
}

#[test]
fn unit_a_command_that_changes_nothing_still_moves_the_selection() {
    let mut buffer = undone("plain");
    buffer.apply(&TextEdit::new(0..5, "plain", 1..3)).unwrap();
    assert_eq!(buffer.selection(), 1..3);
}

#[test]
fn unit_a_command_that_changes_nothing_still_refuses_a_bad_selection() {
    let mut buffer = undone("plain");
    let edit = TextEdit::new(0..5, "plain", 1..9);
    assert_eq!(buffer.apply(&edit), Err(EditorError::InvalidRange));
}
