// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/24 11:25:48.506092
//+ Revised: 	2026/11/25 19:51:08.550488
// -----------------------------------------------------------------------------

//! Keys and composed text on their way to a shell. The test holds the session, as a busy one does,
//! so what would be written stays where it can be read.

use crate::terminal_view::{
    TerminalView,
    tests::{stop, view},
};
use gpui::{
    Bounds, ClipboardItem, Entity, EntityInputHandler, KeyDownEvent, Keystroke, TestAppContext,
    VisualTestContext, point, px, size,
};
use orin_terminal::keyboard::PasteMode;
use std::{cell::Cell, rc::Rc};

/// What `input` leaves waiting for the shell while it is busy.
fn waiting(
    view: &Entity<TerminalView>,
    cx: &mut VisualTestContext,
    input: impl FnOnce(&mut TerminalView, &mut gpui::Window, &mut gpui::Context<TerminalView>),
) -> Vec<u8> {
    let session = view.read_with(cx, |view, _| view.session.clone());
    let _busy = session.lock().unwrap();
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            input(view, window, cx);
            view.take_waiting()
        })
    })
}

/// What pressing `key` leaves waiting.
fn pressed(view: &Entity<TerminalView>, key: &str, cx: &mut VisualTestContext) -> Vec<u8> {
    let event = KeyDownEvent {
        keystroke: Keystroke::parse(key).unwrap(),
        is_held: false,
    };
    waiting(view, cx, |view, window, cx| {
        view.key_down(&event, window, cx)
    })
}

#[gpui::test]
fn component_keys_reach_the_shell_as_it_reads_them(cx: &mut TestAppContext) {
    let (view, cx) = view(cx);
    assert_eq!(pressed(&view, "enter", cx), b"\r");
    assert_eq!(pressed(&view, "ctrl-c", cx), [3]);
    assert_eq!(pressed(&view, "up", cx), b"\x1b[A");
    assert!(
        pressed(&view, "a", cx).is_empty(),
        "a letter is typed as text"
    );
    stop(&view, cx);
}

#[gpui::test]
fn component_shift_page_keys_scroll_the_history_instead(cx: &mut TestAppContext) {
    let (view, cx) = view(cx);
    for key in ["shift-pageup", "shift-pagedown"] {
        assert!(pressed(&view, key, cx).is_empty(), "{key}");
    }
    assert_eq!(pressed(&view, "pageup", cx), b"\x1b[5~");
    stop(&view, cx);
}

#[gpui::test]
fn component_copy_takes_the_screen_and_sends_nothing(cx: &mut TestAppContext) {
    let (view, cx) = view(cx);
    view.update(cx, |view, _| view.snapshot.text = "on screen".into());
    assert!(pressed(&view, "ctrl-shift-c", cx).is_empty());
    let copied = cx.read_from_clipboard().and_then(|item| item.text());
    assert_eq!(copied.as_deref(), Some("on screen"));
    stop(&view, cx);
}

#[gpui::test]
fn component_paste_is_sent_the_way_the_program_asked(cx: &mut TestAppContext) {
    let (view, cx) = view(cx);
    cx.write_to_clipboard(ClipboardItem::new_string("pasted".into()));
    view.update(cx, |view, _| view.snapshot.paste = PasteMode::Plain);
    assert_eq!(pressed(&view, "ctrl-shift-v", cx), b"pasted");
    view.update(cx, |view, _| view.snapshot.paste = PasteMode::Bracketed);
    assert_eq!(
        pressed(&view, "ctrl-shift-v", cx),
        b"\x1b[200~pasted\x1b[201~"
    );
    stop(&view, cx);
}

#[gpui::test]
fn component_composed_text_is_sent_once_it_is_committed(cx: &mut TestAppContext) {
    let (view, cx) = view(cx);
    let composing = waiting(&view, cx, |view, window, cx| {
        view.replace_and_mark_text_in_range(None, "ñ𝄞", None, window, cx);
        assert_eq!(view.marked_text_range(window, cx), Some(0..3), "in UTF-16");
    });
    assert!(composing.is_empty());
    let committed = waiting(&view, cx, |view, window, cx| {
        view.replace_text_in_range(None, "ñ", window, cx);
        assert_eq!(view.marked_text_range(window, cx), None);
    });
    assert_eq!(committed, "ñ".as_bytes());
    stop(&view, cx);
}

#[gpui::test]
fn component_the_input_method_sees_only_what_is_being_composed(cx: &mut TestAppContext) {
    let (view, cx) = view(cx);
    waiting(&view, cx, |view, window, cx| {
        view.replace_and_mark_text_in_range(None, "ab", None, window, cx);
        let mut adjusted = None;
        let text = view.text_for_range(5..9, &mut adjusted, window, cx);
        assert_eq!((text.as_deref(), adjusted), (Some("ab"), Some(0..2)));
        let selected = view.selected_text_range(false, window, cx).unwrap();
        assert_eq!(selected.range, 2..2);
        view.unmark_text(window, cx);
        assert!(view.composition.is_empty());
    });
    stop(&view, cx);
}

#[gpui::test]
fn regression_the_input_methods_window_opens_at_the_cursor(cx: &mut TestAppContext) {
    // GPUI hands over the whole pane, which was given back as the place to open.
    let (view, cx) = view(cx);
    let pane = Bounds::new(point(px(8.), px(16.)), size(px(800.), px(400.)));
    waiting(&view, cx, |view, window, cx| {
        view.snapshot.cursor = (3, 5);
        let cell = view.bounds_for_range(0..1, pane, window, cx).unwrap();
        let place = point(cell.size.width * 5., cell.size.height * 3.);
        assert_eq!(cell.origin, pane.origin + place);
        assert!(cell.size.width < px(50.) && cell.size.height < px(50.));
        let index = view.character_index_for_point(pane.origin, window, cx);
        assert_eq!(index, Some(0));
    });
    stop(&view, cx);
}

#[gpui::test]
fn regression_composed_text_is_not_left_on_screen(cx: &mut TestAppContext) {
    // Nothing redrew the pane, so it stayed under what was committed, or after a cancel.
    let (view, cx) = view(cx);
    let redraws = Rc::new(Cell::new(0));
    let seen = redraws.clone();
    cx.update(|_, cx| {
        cx.observe(&view, move |_, _| seen.set(seen.get() + 1))
            .detach()
    });
    for committed in ["", "に"] {
        waiting(&view, cx, |view, window, cx| {
            view.replace_and_mark_text_in_range(None, "に", None, window, cx);
        });
        cx.run_until_parked();
        redraws.set(0);
        waiting(&view, cx, |view, window, cx| {
            view.replace_text_in_range(None, committed, window, cx);
        });
        cx.run_until_parked();
        assert_eq!(redraws.get(), 1, "after {committed:?}");
    }
    stop(&view, cx);
}
