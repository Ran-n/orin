// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 22:27:51.656146
//+ Revised: 	2026/11/18 00:33:57.520002
// -----------------------------------------------------------------------------

//! The programmer's editing keys in a file tab: each reaches its command, and each is one undo
//! step. The agent composer (a prompt) gets the moves and word deletion, but none of the
//! file-only commands.

use super::*;

/// The editor's text with `|` at the caret, or `[` `]` around the selection.
fn shown(editor: &Entity<TextEditor>, cx: &mut VisualTestContext) -> String {
    update(editor, cx, |view, _, _| {
        let mut text = view.buffer().text().to_owned();
        let selection = view.buffer().selection();
        if selection.is_empty() {
            text.insert(selection.start, '|');
        } else {
            text.insert(selection.end, ']');
            text.insert(selection.start, '[');
        }
        text
    })
}

fn place(editor: &Entity<TextEditor>, cx: &mut VisualTestContext, at: usize) {
    update(editor, cx, |view, _, cx| {
        view.anchor = at;
        view.select(at..at, cx)
    });
}

/// Press `keys` on a file holding `text` with the caret at `at`; the result, then after Ctrl+Z.
fn pressed(cx: &mut TestAppContext, text: &str, at: usize, keys: &str) -> (String, String) {
    let (_directory, _project, editor, cx) = file_editor(cx, text);
    place(&editor, cx, at);
    cx.simulate_keystrokes(keys);
    let after = shown(&editor, cx);
    cx.simulate_keystrokes("ctrl-z");
    (after, shown(&editor, cx))
}

#[gpui::test]
fn component_word_moves_and_word_deletion(cx: &mut TestAppContext) {
    let (_directory, _project, editor, cx) = file_editor(cx, "let total = 1;");
    place(&editor, cx, 0);
    cx.simulate_keystrokes("ctrl-right ctrl-right");
    assert_eq!(shown(&editor, cx), "let total| = 1;");
    cx.simulate_keystrokes("ctrl-shift-left");
    assert_eq!(shown(&editor, cx), "let [total] = 1;");
    cx.simulate_keystrokes("right ctrl-backspace");
    assert_eq!(shown(&editor, cx), "let | = 1;");
    cx.simulate_keystrokes("ctrl-delete");
    assert_eq!(shown(&editor, cx), "let | 1;");
}

#[gpui::test]
fn component_smart_home_and_file_ends(cx: &mut TestAppContext) {
    let (_directory, _project, editor, cx) = file_editor(cx, "a\n    b c");
    place(&editor, cx, 9);
    cx.simulate_keystrokes("home");
    assert_eq!(shown(&editor, cx), "a\n    |b c");
    cx.simulate_keystrokes("home");
    assert_eq!(shown(&editor, cx), "a\n|    b c");
    cx.simulate_keystrokes("ctrl-end");
    assert_eq!(shown(&editor, cx), "a\n    b c|");
    cx.simulate_keystrokes("ctrl-shift-home");
    assert_eq!(shown(&editor, cx), "[a\n    b c]");
}

#[gpui::test]
fn component_line_commands_are_each_one_undo_step(cx: &mut TestAppContext) {
    assert_eq!(
        pressed(cx, "a\nb\nc", 2, "alt-up"),
        ("|b\na\nc".into(), "a\n|b\nc".into())
    );
    assert_eq!(pressed(cx, "a\nb\nc", 2, "alt-down").0, "a\nc\n|b");
    assert_eq!(pressed(cx, "a\nb", 2, "shift-alt-up").0, "a\n|b\nb");
    assert_eq!(
        pressed(cx, "a\nb\nc", 2, "ctrl-shift-k"),
        ("a\n|c".into(), "a\n|b\nc".into())
    );
}

#[gpui::test]
fn component_ctrl_slash_comments_with_the_language_token(cx: &mut TestAppContext) {
    let (after, undone) = pressed(cx, "    let x = 1;", 7, "ctrl-/");
    assert_eq!(after, "    // let| x = 1;");
    assert_eq!(undone, "    let| x = 1;");
}

#[gpui::test]
fn component_enter_keeps_the_indent_and_tab_indents_lines(cx: &mut TestAppContext) {
    let (after, _) = pressed(cx, "    fn f() {", 12, "enter");
    assert_eq!(after, "    fn f() {\n        |");
    let (_directory, _project, editor, cx) = file_editor(cx, "a\nb");
    update(&editor, cx, |view, _, cx| view.select(0..3, cx));
    cx.simulate_keystrokes("tab");
    assert_eq!(shown(&editor, cx), "    [a\n    b]");
    cx.simulate_keystrokes("shift-tab");
    assert_eq!(shown(&editor, cx), "[a\nb]");
}

#[gpui::test]
fn component_pairs_close_step_over_and_delete_together(cx: &mut TestAppContext) {
    let (_directory, _project, editor, cx) = file_editor(cx, "f");
    place(&editor, cx, 1);
    cx.simulate_input("(");
    assert_eq!(shown(&editor, cx), "f(|)");
    cx.simulate_input(")");
    assert_eq!(shown(&editor, cx), "f()|");
    cx.simulate_keystrokes("left backspace");
    assert_eq!(shown(&editor, cx), "f|");
}

#[gpui::test]
fn component_copy_without_a_selection_takes_the_line(cx: &mut TestAppContext) {
    let (_directory, _project, editor, cx) = file_editor(cx, "one\ntwo\n");
    place(&editor, cx, 1);
    cx.simulate_keystrokes("ctrl-x");
    assert_eq!(shown(&editor, cx), "|two\n");
    assert_eq!(
        cx.read_from_clipboard()
            .and_then(|item| item.text())
            .as_deref(),
        Some("one\n")
    );
}

#[gpui::test]
fn component_ctrl_l_selects_the_line_then_the_next(cx: &mut TestAppContext) {
    let (_directory, _project, editor, cx) = file_editor(cx, "a\nb\nc");
    place(&editor, cx, 0);
    cx.simulate_keystrokes("ctrl-l");
    assert_eq!(shown(&editor, cx), "[a\n]b\nc");
    cx.simulate_keystrokes("ctrl-l");
    assert_eq!(shown(&editor, cx), "[a\nb\n]c");
}

#[gpui::test]
fn component_the_composer_ignores_file_only_commands(cx: &mut TestAppContext) {
    let (editor, cx) = prompt(cx);
    cx.simulate_input("a\u{2028}");
    update(&editor, cx, |view, _, cx| {
        view.replace(0..view.buffer().text().len(), "x(", cx);
    });
    cx.simulate_keystrokes("ctrl-/ alt-up ctrl-shift-k ctrl-l ctrl-f");
    assert_eq!(shown(&editor, cx), "x(|");
    update(&editor, cx, |view, _, _| assert!(view.find.is_none()));
    cx.simulate_keystrokes("ctrl-backspace");
    assert_eq!(
        shown(&editor, cx),
        "x|",
        "word deletion works in the composer"
    );
}

#[gpui::test]
fn component_find_counts_steps_and_replaces_all_in_one_undo(cx: &mut TestAppContext) {
    let (_directory, _project, editor, cx) = file_editor(cx, "fn a() {}\nfn b() {}");
    place(&editor, cx, 0);
    cx.simulate_keystrokes("ctrl-h");
    cx.simulate_input("fn");
    update(&editor, cx, |view, _, _| {
        let state = view.find.as_ref().expect("the bar is open");
        assert_eq!((state.current, state.matches.len()), (Some(0), 2));
    });
    cx.simulate_keystrokes("enter");
    assert_eq!(shown(&editor, cx), "fn a() {}\n[fn] b() {}");
    update(&editor, cx, |view, window, cx| {
        let replacement = view.find.as_ref().unwrap().replacement.clone();
        replacement.update(cx, |field, cx| field.replace(0..0, "pub fn", cx));
        view.replace_every(cx);
        view.close_find(window, cx);
    });
    assert_eq!(
        update(&editor, cx, |view, _, _| view.buffer().text().to_owned()),
        "pub fn a() {}\npub fn b() {}"
    );
    cx.simulate_keystrokes("ctrl-z");
    assert_eq!(
        update(&editor, cx, |view, _, _| view.buffer().text().to_owned()),
        "fn a() {}\nfn b() {}"
    );
}

#[gpui::test]
fn component_go_to_line_moves_and_clamps(cx: &mut TestAppContext) {
    let (_directory, _project, editor, cx) = file_editor(cx, "a\nb\nc");
    cx.simulate_keystrokes("ctrl-g");
    cx.simulate_input("2");
    cx.simulate_keystrokes("enter");
    assert_eq!(shown(&editor, cx), "a\n|b\nc");
    cx.simulate_keystrokes("ctrl-g");
    cx.simulate_input("40");
    cx.simulate_keystrokes("enter");
    assert_eq!(shown(&editor, cx), "a\nb\n|c");
}
