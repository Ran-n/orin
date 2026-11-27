// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/25 16:27:18.188399
//+ Revised: 	2026/11/25 19:51:07.612831
// -----------------------------------------------------------------------------

//! Line breaks: a file keeps the ones it uses, and a lone carriage return is drawn as text.

use super::*;

fn paste(cx: &mut VisualTestContext, text: &str) {
    cx.update(|_, cx| cx.write_to_clipboard(gpui::ClipboardItem::new_string(text.into())));
    cx.simulate_keystrokes("ctrl-v");
}

fn text_of(editor: &Entity<TextEditor>, cx: &mut VisualTestContext) -> String {
    update(editor, cx, |view, _, _| view.buffer().text().to_owned())
}

#[gpui::test]
fn regression_text_pasted_into_an_lf_file_takes_its_line_breaks(cx: &mut TestAppContext) {
    // Windows' CRLF went in as it was, and every Enter after it added another.
    let (_directory, _project, editor, cx) = file_editor(cx, "first\nlast\n");
    cx.simulate_keystrokes("ctrl-end");
    paste(cx, "a\r\nb");
    cx.simulate_keystrokes("enter");
    assert_eq!(text_of(&editor, cx), "first\nlast\na\nb\n");
}

#[gpui::test]
fn regression_text_pasted_into_a_crlf_file_takes_its_line_breaks(cx: &mut TestAppContext) {
    // Plain breaks went into a CRLF file as they were.
    let (_directory, _project, editor, cx) = file_editor(cx, "first\r\nlast\r\n");
    cx.simulate_keystrokes("ctrl-end");
    paste(cx, "a\nb\r\nc");
    cx.simulate_keystrokes("enter");
    assert_eq!(text_of(&editor, cx), "first\r\nlast\r\na\r\nb\r\nc\r\n");
}

#[gpui::test]
fn regression_a_single_crlf_does_not_set_what_enter_types(cx: &mut TestAppContext) {
    // Enter looked for any CRLF, while the line commands go by the first line break.
    let (_directory, _project, editor, cx) = file_editor(cx, "a\nb\r\nc");
    cx.simulate_keystrokes("ctrl-end enter");
    assert_eq!(text_of(&editor, cx), "a\nb\r\nc\n");
}

#[gpui::test]
fn regression_text_pasted_into_a_prompt_has_plain_line_breaks(cx: &mut TestAppContext) {
    // A prompt kept the clipboard's CRLF, and Shift+Enter then added more.
    let (editor, cx) = prompt(cx);
    paste(cx, "a\r\nb");
    cx.simulate_keystrokes("shift-enter");
    assert_eq!(text_of(&editor, cx), "a\nb\n");
}

/// The caret is on a line as drawn, and that line ends where the model says.
fn assert_caret_drawn(view: &TextEditor) {
    let (text, caret) = (view.buffer().text(), view.caret());
    let held = view
        .lines
        .iter()
        .any(|line| (line.offset..=line.offset + line.len).contains(&caret));
    assert!(held, "{caret} in {text:?}");
    let (line, _) = view.line_at(caret).unwrap();
    let end = orin_editor::line_end(text, caret);
    assert_eq!(line.offset + line.len, end, "{caret} in {text:?}");
}

/// Every place Right reaches from the start of `text`, and End, is drawn.
fn check_every_caret(cx: &mut TestAppContext, text: &str) {
    let (_directory, _project, editor, cx) = file_editor(cx, text);
    cx.simulate_keystrokes("ctrl-home");
    for _ in 0..text.len() {
        update(&editor, cx, |view, _, _| assert_caret_drawn(view));
        cx.simulate_keystrokes("right");
    }
    cx.simulate_keystrokes("ctrl-home end");
    update(&editor, cx, |view, _, _| {
        assert_eq!(view.caret(), orin_editor::line_end(text, 0));
        assert_caret_drawn(view);
    });
}

#[gpui::test]
fn regression_a_lone_carriage_return_never_hides_the_caret(cx: &mut TestAppContext) {
    // Every CR at a line's end was left out as drawn, but the caret could stand after one, where no
    // line held it.
    check_every_caret(cx, "a\r\r\nb");
}

#[gpui::test]
fn regression_a_carriage_return_ending_the_text_is_part_of_its_line(cx: &mut TestAppContext) {
    // End stopped before it, where the model's line ends after it.
    check_every_caret(cx, "a\r");
}
