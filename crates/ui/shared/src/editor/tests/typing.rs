/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/16 12:25:41.958192
+ Revised: 	2026/12/02 16:35:30.683088
*/

//! Text going in: keys, IME composition, the clipboard, and Enter.

use super::*;

#[gpui::test]
fn prompt_renders_measured_native_input_and_accepts_keyboard_text(cx: &mut TestAppContext) {
    let (editor, cx) = prompt(cx);
    cx.simulate_input("Intention 🌱");
    update(&editor, cx, |view, _, _| {
        assert_eq!(view.buffer().text(), "Intention 🌱");
        assert!(view.document().is_none());
        assert!(!view.dirty());
        let controls = view.controls.borrow();
        let bounds = controls
            .get("test-prompt")
            .expect("native input measured during paint");
        assert!(bounds.enabled && bounds.width > 0. && bounds.height > 0.);
        assert!(view.bounds.is_some());
        assert!(!view.lines.is_empty());
    });
}

#[gpui::test]
fn utf16_replacement_and_adjusted_ranges_do_not_split_surrogates(cx: &mut TestAppContext) {
    let (editor, cx) = prompt(cx);
    update(&editor, cx, |view, window, cx| {
        view.replace_text_in_range(None, "a🌱éz", window, cx);
        let mut adjusted = None;
        assert_eq!(
            view.text_for_range(2..3, &mut adjusted, window, cx)
                .as_deref(),
            Some("🌱")
        );
        assert_eq!(adjusted, Some(1..3));
        view.replace_text_in_range(Some(1..3), "oak", window, cx);
        assert_eq!(view.buffer().text(), "aoakéz");
        assert_eq!(
            view.selected_text_range(false, window, cx).unwrap().range,
            4..4
        );
        assert_eq!(
            view.text_for_range(99..100, &mut adjusted, window, cx)
                .as_deref(),
            Some("")
        );
        assert_eq!(adjusted, Some(6..6));
    });
}

#[gpui::test]
fn ime_composition_replaces_marked_text_and_commits_without_losing_unicode(
    cx: &mut TestAppContext,
) {
    let (editor, cx) = prompt(cx);
    update(&editor, cx, |view, window, cx| {
        view.replace_and_mark_text_in_range(None, "🌱é", Some(2..3), window, cx);
        assert_eq!(view.marked_text_range(window, cx), Some(0..3));
        assert_eq!(
            view.selected_text_range(false, window, cx).unwrap().range,
            2..3
        );
        view.replace_and_mark_text_in_range(None, "oak", Some(3..3), window, cx);
        assert_eq!(view.buffer().text(), "oak");
        assert_eq!(view.marked_text_range(window, cx), Some(0..3));
        view.replace_text_in_range(None, "carballo", window, cx);
        assert_eq!(view.buffer().text(), "carballo");
        assert!(view.marked_text_range(window, cx).is_none());
        view.undo(cx);
        assert_eq!(view.buffer().text(), "oak");
        view.redo(cx);
        assert_eq!(view.buffer().text(), "carballo");
    });
}

#[gpui::test]
fn oversized_ime_update_preserves_original_marked_range_and_exposes_error(cx: &mut TestAppContext) {
    let (editor, cx) = prompt(cx);
    update(&editor, cx, |view, window, cx| {
        view.replace_and_mark_text_in_range(None, "é", Some(1..1), window, cx);
        let original_mark = view.marked.clone();
        let selection = view.buffer().selection();
        // Regression: a refused edit must not install an out-of-bounds composition range.
        view.replace_and_mark_text_in_range(
            None,
            &"x".repeat(MAX_FILE_BYTES + 1),
            Some(1..1),
            window,
            cx,
        );
        assert_eq!(view.buffer().text(), "é");
        assert_eq!(view.marked, original_mark);
        assert_eq!(view.buffer().selection(), selection);
        assert!(view.error.is_some());
        view.replace_text_in_range(None, &"x".repeat(MAX_FILE_BYTES + 1), window, cx);
        assert_eq!(view.buffer().text(), "é");
        assert_eq!(view.marked, original_mark);
        assert_eq!(view.buffer().selection(), selection);
        view.unmark_text(window, cx);
        assert!(view.marked_text_range(window, cx).is_none());
    });
}

#[gpui::test]
fn clipboard_paste_cut_undo_and_redo_use_native_shortcut_wiring(cx: &mut TestAppContext) {
    let (editor, cx) = prompt(cx);
    cx.update(|_, cx| cx.write_to_clipboard(gpui::ClipboardItem::new_string("a🌱é".into())));
    cx.simulate_keystrokes("ctrl-v ctrl-a ctrl-x");
    update(&editor, cx, |view, _, _| {
        assert!(view.buffer().text().is_empty())
    });
    cx.simulate_keystrokes("ctrl-z");
    update(&editor, cx, |view, _, _| {
        assert_eq!(view.buffer().text(), "a🌱é")
    });
    cx.simulate_keystrokes("ctrl-shift-z");
    update(&editor, cx, |view, _, _| {
        assert!(view.buffer().text().is_empty())
    });
}

#[gpui::test]
fn enter_submits_prompt_and_shift_enter_inserts_newline(cx: &mut TestAppContext) {
    let (editor, cx) = prompt(cx);
    let events = Rc::new(RefCell::new(Vec::new()));
    let output = events.clone();
    let _subscription = editor.update(cx, |_, cx| {
        cx.subscribe(&editor, move |_, _, action, _| {
            output.borrow_mut().push(action.clone())
        })
    });
    cx.simulate_input("intention");
    cx.simulate_keystrokes("enter shift-enter ctrl-s");
    assert_eq!(events.borrow().len(), 1);
    assert!(matches!(events.borrow()[0], EditorAction::Submit));
    update(&editor, cx, |view, _, _| {
        assert_eq!(view.buffer().text(), "intention\n")
    });
}

#[gpui::test]
fn with_ctrl_enter_chosen_enter_adds_a_line_and_ctrl_enter_submits(cx: &mut TestAppContext) {
    let (editor, cx) = prompt(cx);
    update(&editor, cx, |view, _, _| {
        view.send_key = orin_settings::SendKey::CtrlEnter
    });
    let events = Rc::new(RefCell::new(Vec::new()));
    let output = events.clone();
    let _subscription = editor.update(cx, |_, cx| {
        cx.subscribe(&editor, move |_, _, action, _| {
            output.borrow_mut().push(action.clone())
        })
    });
    cx.simulate_input("long");
    cx.simulate_keystrokes("enter shift-enter");
    assert!(
        events.borrow().is_empty(),
        "Enter and Shift+Enter add lines"
    );
    cx.simulate_keystrokes("ctrl-enter");
    assert_eq!(events.borrow().len(), 1);
    assert!(matches!(events.borrow()[0], EditorAction::Submit));
    update(&editor, cx, |view, _, _| {
        assert_eq!(
            view.buffer().text(),
            "long

"
        )
    });
}
