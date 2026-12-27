/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/25 16:27:18.313910
+ Revised: 	2026/12/27 03:40:24.910030
*/

//! The keys of the find bar: which the whole bar answers and which only its fields, and what the
//! line field says.

use super::*;
use crate::editor::find::FindMode;

/// A file holding `text`, with the bar opened by `key`.
fn opened<'a>(
    cx: &'a mut TestAppContext,
    text: &str,
    key: &str,
) -> (TempDir, Entity<TextEditor>, &'a mut VisualTestContext) {
    let (directory, _project, editor, cx) = file_editor(cx, text);
    cx.simulate_keystrokes(key);
    (directory, editor, cx)
}

fn error(editor: &Entity<TextEditor>, cx: &mut VisualTestContext) -> Option<String> {
    update(editor, cx, |view, _, _| view.error.clone())
}

fn query(editor: &Entity<TextEditor>, cx: &mut VisualTestContext) -> Option<String> {
    update(editor, cx, |view, _, cx| view.query_text(cx))
}

fn mode(editor: &Entity<TextEditor>, cx: &mut VisualTestContext) -> Option<FindMode> {
    update(editor, cx, |view, _, _| {
        view.find.as_ref().map(|state| state.mode)
    })
}

#[gpui::test]
fn regression_enter_on_a_find_bar_button_presses_it(cx: &mut TestAppContext) {
    // The bar took Enter for the next match wherever the keyboard was in it.
    let (_directory, editor, cx) = opened(cx, "one one", "ctrl-h");
    cx.simulate_input("one");
    // Aa, previous, next, close, the replacement, Replace and Replace all.
    for _ in 0..7 {
        cx.run_until_parked();
        cx.simulate_keystrokes("tab");
    }
    cx.simulate_keystrokes("enter");
    update(&editor, cx, |view, _, _| {
        assert_eq!(view.buffer().text(), " ", "both were replaced by nothing");
    });
}

#[gpui::test]
fn component_enter_in_the_replace_field_steps_to_the_next_match(cx: &mut TestAppContext) {
    let (_directory, editor, cx) = opened(cx, "one one", "ctrl-h");
    cx.simulate_input("one");
    update(&editor, cx, |view, window, cx| {
        let field = view.find.as_ref().unwrap().replacement.read(cx);
        window.focus(&field.focus);
        assert_eq!(view.buffer().selection(), 0..3);
    });
    cx.simulate_keystrokes("enter");
    update(&editor, cx, |view, _, _| {
        assert_eq!(view.buffer().selection(), 4..7);
        assert_eq!(view.buffer().text(), "one one");
    });
}

#[gpui::test]
fn regression_ctrl_h_in_the_find_field_adds_the_replace_field(cx: &mut TestAppContext) {
    // The keys that open the bar did nothing while typing in it.
    let (_directory, editor, cx) = opened(cx, "one ONE", "ctrl-f");
    cx.simulate_input("oNe");
    cx.simulate_keystrokes("ctrl-h");
    let replacing = FindMode::Find { replace: true };
    assert_eq!(mode(&editor, cx), Some(replacing));
    assert_eq!(query(&editor, cx).as_deref(), Some("oNe"), "as typed");
}

#[gpui::test]
fn regression_ctrl_g_in_the_find_field_asks_for_a_line(cx: &mut TestAppContext) {
    let (_directory, editor, cx) = opened(cx, "one ONE", "ctrl-f");
    cx.simulate_input("one");
    cx.simulate_keystrokes("ctrl-g");
    assert_eq!(mode(&editor, cx), Some(FindMode::GoToLine));
    assert_eq!(query(&editor, cx).as_deref(), Some(""));
}

#[gpui::test]
fn regression_ctrl_s_in_the_find_field_saves_the_file(cx: &mut TestAppContext) {
    // Saving took a click in the text first.
    let (_directory, editor, cx) = opened(cx, "one", "ctrl-f");
    let saves = Rc::new(std::cell::Cell::new(0));
    let count = saves.clone();
    let _subscription = editor.update(cx, |_, cx| {
        cx.subscribe(&editor, move |_, _, action, _| {
            count.set(count.get() + usize::from(matches!(action, EditorAction::Save)));
        })
    });
    cx.simulate_keystrokes("ctrl-s");
    assert_eq!(saves.get(), 1);
}

#[gpui::test]
fn regression_a_number_typed_after_a_word_takes_the_note_away(cx: &mut TestAppContext) {
    // "Type a line number" stayed over the last line until the next edit.
    let (_directory, editor, cx) = opened(cx, "a\nb\nc", "ctrl-g");
    cx.simulate_input("abc");
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    assert!(
        error(&editor, cx).is_some(),
        "kept until something is typed"
    );
    cx.simulate_keystrokes("ctrl-a");
    cx.simulate_input("2");
    assert_eq!(error(&editor, cx), None, "typing over it is enough");
    cx.simulate_keystrokes("enter");
    update(&editor, cx, |view, _, _| assert_eq!(view.caret(), 2));
}

#[gpui::test]
fn regression_closing_the_line_field_takes_its_note_away(cx: &mut TestAppContext) {
    let (_directory, editor, cx) = opened(cx, "a\nb\nc", "ctrl-g");
    cx.simulate_input("abc");
    cx.simulate_keystrokes("enter escape");
    assert_eq!(error(&editor, cx), None);
}

#[gpui::test]
fn regression_the_line_field_does_not_say_find(cx: &mut TestAppContext) {
    // It reuses the query field, with that field's placeholder.
    let (_directory, editor, cx) = opened(cx, "a", "ctrl-g");
    let says = |cx: &mut VisualTestContext| {
        update(&editor, cx, |view, _, cx| {
            view.find.as_ref().unwrap().query.read(cx).placeholder
        })
    };
    assert_eq!(says(cx), "Line number");
    cx.simulate_keystrokes("ctrl-f");
    assert_eq!(says(cx), "Find");
}

#[gpui::test]
fn component_an_open_bar_follows_the_language(cx: &mut TestAppContext) {
    use orin_i18n::{Language, set_current, within};
    within(Language::English, || {
        let (_directory, editor, cx) = opened(cx, "a", "ctrl-h");
        set_current(Language::Galician);
        update(&editor, cx, |_, _, cx| cx.notify());
        cx.run_until_parked();
        let shown = update(&editor, cx, |view, _, cx| {
            let state = view.find.as_ref().unwrap();
            let fields = [&state.query, &state.replacement];
            fields.map(|field| field.read(cx).placeholder)
        });
        assert_eq!(shown, ["Buscar", "Substituír"]);
    });
}
