/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/29 23:28:01.649297
+ Revised: 	2026/12/02 16:35:30.643654
*/

//! A masked field: bullets drawn and measured per grapheme, one line, no copy, cut or undo, and
//! what was typed nowhere but in its owner's hands.

use super::*;
use crate::editor::BULLET;
use gpui::ClipboardItem;
use proptest::prelude::*;

fn masked(cx: &mut TestAppContext) -> (Entity<TextEditor>, &mut VisualTestContext) {
    let (editor, cx) = cx.add_window_view(|_, cx| {
        TextEditor::masked_prompt("test-password", Default::default(), cx)
    });
    update(&editor, cx, |view, window, _| window.focus(&view.focus));
    cx.run_until_parked();
    (editor, cx)
}

#[gpui::test]
fn component_typing_draws_one_bullet_per_grapheme(cx: &mut TestAppContext) {
    let (editor, cx) = masked(cx);
    cx.simulate_input("pass e\u{301} 🌱");
    update(&editor, cx, |view, _, _| {
        assert_eq!(view.masked_text(), Some("pass e\u{301} 🌱"));
        assert_eq!(view.buffer().text(), BULLET.repeat(8));
        assert!(view.is_masked());
    });
}

#[gpui::test]
fn component_backspace_and_a_selection_edit_the_text_under_the_bullets(cx: &mut TestAppContext) {
    let (editor, cx) = masked(cx);
    cx.simulate_input("abcdef");
    cx.simulate_keystrokes("backspace left left shift-left");
    cx.simulate_input("X");
    update(&editor, cx, |view, _, _| {
        assert_eq!(view.masked_text(), Some("abXde"));
        assert_eq!(view.buffer().text(), BULLET.repeat(5));
    });
}

#[gpui::test]
fn component_a_masked_field_is_one_line(cx: &mut TestAppContext) {
    let (editor, cx) = masked(cx);
    cx.simulate_input("one");
    cx.simulate_keystrokes("shift-enter");
    update(&editor, cx, |view, window, cx| {
        view.replace_text_in_range(None, "\r\ntwo", window, cx);
        assert_eq!(view.masked_text(), Some("onetwo"));
        assert!(!view.buffer().text().contains('\n'));
    });
}

#[gpui::test]
fn component_copy_and_cut_leave_the_clipboard_alone(cx: &mut TestAppContext) {
    let (editor, cx) = masked(cx);
    cx.write_to_clipboard(ClipboardItem::new_string("before".into()));
    cx.simulate_input("secret-text");
    cx.simulate_keystrokes("ctrl-a ctrl-c ctrl-x");
    assert_eq!(
        cx.read_from_clipboard()
            .and_then(|item| item.text())
            .as_deref(),
        Some("before")
    );
    update(&editor, cx, |view, _, _| {
        assert_eq!(view.masked_text(), Some("secret-text"), "cut took nothing");
    });
}

#[gpui::test]
fn component_paste_types_into_it_and_undo_does_nothing(cx: &mut TestAppContext) {
    let (editor, cx) = masked(cx);
    cx.write_to_clipboard(ClipboardItem::new_string("pasted".into()));
    cx.simulate_keystrokes("ctrl-v ctrl-z");
    update(&editor, cx, |view, _, _| {
        assert_eq!(view.masked_text(), Some("pasted"));
    });
    cx.simulate_keystrokes("ctrl-shift-z ctrl-y");
    update(&editor, cx, |view, _, _| {
        assert_eq!(view.masked_text(), Some("pasted"));
    });
}

#[gpui::test]
fn component_an_input_method_s_composition_is_drawn_as_bullets(cx: &mut TestAppContext) {
    let (editor, cx) = masked(cx);
    cx.simulate_input("pw");
    update(&editor, cx, |view, window, cx| {
        view.replace_and_mark_text_in_range(None, "k", None, window, cx);
        view.replace_and_mark_text_in_range(None, "ka", None, window, cx);
        assert_eq!(
            view.buffer().text(),
            BULLET.repeat(4),
            "composed text is bullets"
        );
        let mut adjusted = None;
        let told = view.text_for_range(0..10, &mut adjusted, window, cx);
        assert_eq!(
            told,
            Some(BULLET.repeat(4)),
            "the system's text services see bullets"
        );
        let marked = view.marked_text_range(window, cx);
        assert_eq!(marked, Some(2..4), "the composition stays marked");
        view.replace_text_in_range(None, "\u{304b}", window, cx);
        assert_eq!(view.masked_text(), Some("pw\u{304b}"));
        assert_eq!(view.buffer().text(), BULLET.repeat(3));
        assert_eq!(view.marked_text_range(window, cx), None);
    });
}

#[gpui::test]
fn component_a_cancelled_composition_leaves_the_text_as_it_was(cx: &mut TestAppContext) {
    let (editor, cx) = masked(cx);
    cx.simulate_input("pw");
    update(&editor, cx, |view, window, cx| {
        view.replace_and_mark_text_in_range(None, "ka", None, window, cx);
        view.replace_and_mark_text_in_range(None, "", None, window, cx);
        assert_eq!(view.masked_text(), Some("pw"));
        assert_eq!(view.buffer().text(), BULLET.repeat(2));
        assert_eq!(view.marked_text_range(window, cx), None);
    });
}

#[gpui::test]
fn component_clear_empties_the_field(cx: &mut TestAppContext) {
    let (editor, cx) = masked(cx);
    cx.simulate_input("typed");
    update(&editor, cx, |view, _, cx| view.clear(cx));
    update(&editor, cx, |view, _, _| {
        assert_eq!(view.masked_text(), Some(""));
        assert_eq!(view.buffer().text(), "");
    });
}

#[gpui::test]
fn component_a_plain_prompt_has_no_masked_text(cx: &mut TestAppContext) {
    let (editor, cx) = prompt(cx);
    cx.simulate_input("plain");
    update(&editor, cx, |view, _, _| {
        assert_eq!(view.masked_text(), None);
        assert!(!view.is_masked());
    });
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(32))]

    /// Whatever is typed, the buffer (all the driver, a log line about the editor or the system's
    /// text services can see) holds only bullets, and copying leaves the clipboard as it was.
    #[test]
    fn property_typed_text_never_leaves_the_masked_field(typed in "[a-zA-Z0-9 !-~é🌱]{1,24}") {
        let cx = TestAppContext::single();
        let mut cx = cx;
        let (editor, cx) = masked(&mut cx);
        cx.write_to_clipboard(ClipboardItem::new_string("before".into()));
        cx.simulate_input(&typed);
        cx.simulate_keystrokes("ctrl-a ctrl-c ctrl-x");
        let clipboard = cx.read_from_clipboard().and_then(|item| item.text());
        prop_assert_eq!(clipboard.as_deref(), Some("before"));
        let (buffer, debug) = update(&editor, cx, |view, _, _| {
            (view.buffer().text().to_owned(), format!("{:?}", view.masked))
        });
        prop_assert!(buffer.chars().all(|c| c.to_string() == BULLET), "{}", buffer);
        // The whole description, not a search for the text in it: one letter such as "c" is in
        // "redacted" itself.
        prop_assert_eq!(debug, "Some(Hidden(redacted))");
    }
}

#[gpui::test]
fn component_the_eye_shows_the_text_and_hides_it_again(cx: &mut TestAppContext) {
    let (editor, cx) = masked(cx);
    cx.simulate_input("abc");
    update(&editor, cx, |view, _, cx| {
        view.reveal(crate::editor::Reveal::Text, cx)
    });
    cx.simulate_keystrokes("left");
    cx.simulate_input("X");
    update(&editor, cx, |view, _, cx| {
        assert_eq!(view.buffer().text(), "abXc");
        view.reveal(crate::editor::Reveal::Bullets, cx);
        assert_eq!(view.buffer().text(), BULLET.repeat(4));
        assert_eq!(view.masked_text(), Some("abXc"));
        assert_eq!(
            view.caret(),
            3 * BULLET.len(),
            "the caret stays after the X"
        );
    });
}
