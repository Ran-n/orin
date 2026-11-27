// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/23 16:57:10.358690
//+ Revised: 	2026/11/24 07:49:16.047767
// -----------------------------------------------------------------------------

//! Up, Down and the page keys keep the column the run of moves began at, across shorter lines.

use super::*;

const LADDER: &str = "a long first line\nab\n\nanother long line";

fn caret(editor: &Entity<TextEditor>, cx: &mut VisualTestContext) -> usize {
    update(editor, cx, |view, _, _| view.caret())
}

#[gpui::test]
fn regression_crossing_short_lines_returns_to_the_column(cx: &mut TestAppContext) {
    // Each short line used to become the new column.
    let (_directory, _project, editor, cx) = file_editor(cx, LADDER);
    update(&editor, cx, |view, _, cx| view.select(10..10, cx));
    cx.simulate_keystrokes("down down down");
    let last_line = LADDER.rfind('\n').unwrap() + 1;
    assert_eq!(caret(&editor, cx), last_line + 10);
    cx.simulate_keystrokes("shift-up shift-up shift-up");
    assert_eq!(caret(&editor, cx), 10);
    cx.simulate_keystrokes("left left up pagedown");
    assert_eq!(
        caret(&editor, cx),
        last_line + 9,
        "a move sideways begins a new column"
    );
}

#[gpui::test]
fn component_typing_forgets_the_column(cx: &mut TestAppContext) {
    let (_directory, _project, editor, cx) = file_editor(cx, LADDER);
    update(&editor, cx, |view, _, cx| view.select(10..10, cx));
    cx.simulate_keystrokes("down");
    cx.simulate_input("c");
    cx.simulate_keystrokes("up");
    assert_eq!(caret(&editor, cx), 3);
}

#[gpui::test]
fn regression_a_wrapped_prompt_keeps_its_horizontal_place(cx: &mut TestAppContext) {
    let (editor, cx) = prompt(cx);
    cx.simulate_input("wide enough first row");
    cx.simulate_keystrokes("shift-enter");
    cx.simulate_input("b");
    cx.simulate_keystrokes("shift-enter");
    cx.simulate_input("wide enough third row");
    cx.run_until_parked();
    let end = caret(&editor, cx);
    cx.simulate_keystrokes("up up down down");
    assert_eq!(caret(&editor, cx), end);
}
