// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/23 16:57:10.048149
//+ Revised: 	2026/11/24 07:49:16.161255
// -----------------------------------------------------------------------------

//! Which modifiers make a key a shortcut: Ctrl or Cmd, and never AltGr, which Windows reports as
//! Ctrl+Alt and which types characters.

use super::*;

#[gpui::test]
fn regression_altgr_is_left_to_the_keyboard_layout(cx: &mut TestAppContext) {
    // On a Polish keyboard AltGr+A, S, Z and L type letters; they selected, saved and undid.
    let (_directory, _project, editor, cx) = file_editor(cx, "one\ntwo");
    update(&editor, cx, |view, _, cx| {
        view.replace(0..0, "x", cx);
        view.select(1..1, cx);
    });
    cx.write_to_clipboard(gpui::ClipboardItem::new_string("pasted".into()));
    let saves = Rc::new(RefCell::new(0));
    let seen = saves.clone();
    let _subscription = cx.update(|_, cx| {
        cx.subscribe(&editor, move |_, action, _| {
            if matches!(action, EditorAction::Save) {
                *seen.borrow_mut() += 1;
            }
        })
    });
    cx.simulate_keystrokes("ctrl-alt-a ctrl-alt-s ctrl-alt-z ctrl-alt-v ctrl-alt-x ctrl-alt-l");
    cx.simulate_keystrokes("ctrl-alt-f ctrl-alt-g ctrl-alt-h ctrl-alt-/ ctrl-alt-shift-k");
    update(&editor, cx, |view, _, _| {
        assert_eq!(view.buffer().text(), "xone\ntwo");
        assert_eq!(view.buffer().selection(), 1..1);
        assert!(view.find.is_none());
    });
    assert_eq!(*saves.borrow(), 0);
}

#[gpui::test]
fn regression_copy_and_cut_with_nothing_selected_keep_the_clipboard(cx: &mut TestAppContext) {
    // In a prompt, Ctrl+C with no selection replaced the clipboard with nothing.
    let (editor, cx) = prompt(cx);
    cx.simulate_input("draft");
    cx.write_to_clipboard(gpui::ClipboardItem::new_string("kept".into()));
    for keys in ["ctrl-c", "ctrl-x"] {
        cx.simulate_keystrokes(keys);
        let held = cx.read_from_clipboard().and_then(|item| item.text());
        assert_eq!(held.as_deref(), Some("kept"), "{keys}");
    }
    update(&editor, cx, |view, _, _| {
        assert_eq!(view.buffer().text(), "draft")
    });
}

#[gpui::test]
fn regression_shift_after_select_all_and_after_undo_extends_the_new_selection(
    cx: &mut TestAppContext,
) {
    // Both kept the anchor and caret end of whatever was selected before.
    let (editor, cx) = prompt(cx);
    cx.simulate_input("abcdef");
    cx.simulate_keystrokes("shift-left ctrl-a shift-left");
    update(&editor, cx, |view, _, _| {
        assert_eq!(view.buffer().selection(), 0..5)
    });
    cx.simulate_keystrokes("end shift-left shift-left x ctrl-z shift-right");
    update(&editor, cx, |view, _, _| {
        assert_eq!(view.buffer().text(), "abcdef");
        assert_eq!(view.caret(), view.buffer().selection().end);
        assert_eq!(view.anchor, view.buffer().selection().start);
    });
}

#[gpui::test]
fn regression_a_drag_ends_when_the_button_comes_up_elsewhere(cx: &mut TestAppContext) {
    // Without hearing the button come up, the next move over the editor went on selecting.
    let (editor, cx) = prompt(cx);
    cx.simulate_input("abcdef");
    let place = update(&editor, cx, |view, _, _| {
        view.bounds.unwrap().origin + point(px(14.), px(14.))
    });
    cx.simulate_mouse_down(place, MouseButton::Left, Modifiers::none());
    update(&editor, cx, |view, _, _| assert!(view.dragging));
    cx.simulate_mouse_move(place + point(px(30.), px(0.)), None, Modifiers::none());
    update(&editor, cx, |view, _, _| {
        assert!(!view.dragging);
        assert!(view.buffer().selection().is_empty());
    });
    cx.simulate_mouse_down(place, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_up(
        point(px(-20.), px(-20.)),
        MouseButton::Left,
        Modifiers::none(),
    );
    update(&editor, cx, |view, _, _| assert!(!view.dragging));
}

#[gpui::test]
fn contract_every_reserved_key_is_one_the_editor_takes(cx: &mut TestAppContext) {
    // The list Settings › Keyboard refuses is the editor's own: each key in it does something.
    for key in crate::keymap::EDITING_KEYS {
        let (_directory, _project, editor, cx) = file_editor(cx, "one two\n  one two\nlast");
        update(&editor, cx, |view, _, cx| {
            view.replace(9..9, "x", cx);
            view.replace(9..9, "y", cx);
            if *key == "ctrl-shift-z" || *key == "ctrl-y" {
                view.undo(cx);
            }
            let middle = if key.ends_with("c") { 14..17 } else { 14..14 };
            view.select(middle, cx);
        });
        cx.write_to_clipboard(gpui::ClipboardItem::new_string("pasted".into()));
        let saved = Rc::new(RefCell::new(false));
        let seen = saved.clone();
        let _subscription = cx.update(|_, cx| {
            cx.subscribe(&editor, move |_, action, _| {
                *seen.borrow_mut() |= matches!(action, EditorAction::Save);
            })
        });
        let before = state(&editor, cx);
        cx.simulate_keystrokes(key);
        assert!(*saved.borrow() || state(&editor, cx) != before, "{key}");
    }
}

/// What a key can change: the text, the selection, the find bar, and the clipboard.
fn state(
    editor: &Entity<TextEditor>,
    cx: &mut VisualTestContext,
) -> (String, std::ops::Range<usize>, bool, Option<String>) {
    let clipboard = cx.read_from_clipboard().and_then(|item| item.text());
    update(editor, cx, |view, _, _| {
        let buffer = view.buffer();
        let text = buffer.text().to_owned();
        (text, buffer.selection(), view.find.is_some(), clipboard)
    })
}
