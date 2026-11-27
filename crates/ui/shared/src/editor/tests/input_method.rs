// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/23 16:57:10.623666
//+ Revised: 	2026/11/23 16:57:10.623666
// -----------------------------------------------------------------------------

//! Where an input method is told the text is, so its candidates open beside the caret.

use super::*;
use gpui::{Bounds, Pixels};

fn told(
    editor: &Entity<TextEditor>,
    cx: &mut VisualTestContext,
    at: usize,
) -> (Bounds<Pixels>, Bounds<Pixels>) {
    update(editor, cx, |view, window, cx| {
        let canvas = view.bounds.unwrap();
        let caret = view
            .bounds_for_range(at..at, canvas, window, cx)
            .expect("laid out");
        (canvas, caret)
    })
}

#[gpui::test]
fn regression_an_input_method_is_told_where_the_caret_is(cx: &mut TestAppContext) {
    // It was told the whole editor, so candidates opened at the editor's middle.
    let (_directory, _project, editor, cx) = file_editor(cx, "é one\ntwo three");
    let (canvas, start) = told(&editor, cx, 0);
    // Offsets are UTF-16: "é" is one unit and two bytes.
    let (_, second) = told(&editor, cx, 10);
    let (line, left) = update(&editor, cx, |view, _, _| {
        let geometry = view.geometry();
        (px(geometry.line), px(geometry.left))
    });
    assert_eq!(start.left(), canvas.left() + left);
    assert_eq!(start.size.height, line);
    assert_eq!(second.top(), start.top() + line);
    assert!(second.left() > start.left() && second.right() < canvas.right());
}

#[gpui::test]
fn component_a_wrapped_prompt_tells_the_drawn_row(cx: &mut TestAppContext) {
    let (editor, cx, text) = super::wrapping::wrapped_prompt(cx);
    let (_, start) = told(&editor, cx, 0);
    let (_, end) = told(&editor, cx, text.len());
    assert!(end.top() > start.top(), "the end is on a lower row");
}
