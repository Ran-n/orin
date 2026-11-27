// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/23 17:02:11.438211
//+ Revised: 	2026/11/25 19:51:05.840527
// -----------------------------------------------------------------------------

//! Using a control from the keyboard: a tab stop with a ring while it has the keyboard, Tab and
//! Shift+Tab to the next and previous one in the order drawn, and Enter or Space to press it. A
//! press of the mouse leaves the keyboard where it is, so a toolbar never takes it from an editor.

use super::reveal::{self, Place, RevealFocused};
use gpui::{
    App, Context, Div, InteractiveElement, KeyDownEvent, MouseButton, MouseDownEvent, Stateful,
    StyleRefinement, Window, prelude::*, rgb,
};
use std::rc::Rc;

/// How wide the ring is, in logical pixels. It is drawn inside the control, whose size is fixed
/// (its padding gives way to the ring).
pub const RING: f32 = 2.0;

/// The action a press runs.
pub type Press<T> = Rc<dyn Fn(&mut T, &mut Window, &mut Context<T>)>;

/// Which presses of a quick series (a double click) act on a control.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Presses {
    /// Each one, as for a control pressed several times in a row.
    Each,
    /// The first alone: by the second, something else may have taken the control's place.
    First,
}

impl Presses {
    /// Whether the press that is the `click_count`th of its series acts.
    fn act(self, click_count: usize) -> bool {
        self == Self::Each || click_count <= 1
    }
}

/// How a control is pressed: the colour of its ring, which presses act, and what they do.
pub(super) struct Pressing<T> {
    pub ring: u32,
    pub presses: Presses,
    pub press: Press<T>,
}

/// Moves the keyboard to the next tab stop for Tab, or the previous for Shift+Tab. False for any
/// other key, and with any other modifier, which a shortcut may own.
pub fn move_focus(event: &KeyDownEvent, window: &mut Window) -> bool {
    let modifiers = event.keystroke.modifiers;
    let plain = !(modifiers.control || modifiers.alt || modifiers.platform);
    if event.keystroke.key != "tab" || !plain {
        return false;
    }
    if modifiers.shift {
        window.focus_prev();
    } else {
        window.focus_next();
    }
    true
}

/// [`move_focus`], bringing the control that gets the keyboard into view.
pub fn focus_by_tab(event: &KeyDownEvent, window: &mut Window, cx: &mut App) -> bool {
    let moved = move_focus(event, window);
    if moved {
        reveal::reveal_focused(window, cx);
    }
    moved
}

/// Lets Tab and Shift+Tab move the keyboard among the tab stops inside `area`, wherever in it
/// the keyboard is and nothing there uses Tab itself.
pub fn tab_moves_focus<E: InteractiveElement>(area: E) -> E {
    area.on_key_down(|event, window, cx| {
        if focus_by_tab(event, window, cx) {
            cx.stop_propagation();
        }
    })
}

/// The style of a control that has the keyboard: its ring, a border in `ring`'s colour.
pub fn ring_style(style: StyleRefinement, ring: u32) -> StyleRefinement {
    style.border_2().border_color(rgb(ring))
}

/// Makes `control` pressable, by a left click, or Enter or Space while it has the keyboard, and
/// a tab stop. Its ring is drawn in `ring`, a colour that stands out from its ground.
pub fn pressable<T: 'static>(
    control: Stateful<Div>,
    ring: u32,
    cx: &Context<T>,
    press: Press<T>,
) -> Stateful<Div> {
    let pressing = Pressing {
        ring,
        presses: Presses::Each,
        press,
    };
    pressed_by(control, pressing, cx)
}

/// [`pressable`], by the first press of a double click alone: for a control that may be left under
/// the pointer when another, pressed there, goes.
pub fn pressable_once<T: 'static>(
    control: Stateful<Div>,
    ring: u32,
    cx: &Context<T>,
    press: Press<T>,
) -> Stateful<Div> {
    let pressing = Pressing {
        ring,
        presses: Presses::First,
        press,
    };
    pressed_by(control, pressing, cx)
}

/// [`pressable`], for a control that says which presses act.
pub(super) fn pressed_by<T: 'static>(
    control: Stateful<Div>,
    pressing: Pressing<T>,
    cx: &Context<T>,
) -> Stateful<Div> {
    let Pressing {
        ring,
        presses: acting,
        press,
    } = pressing;
    let by_key = press.clone();
    let place = Place::default();
    control
        .child(place.tracker())
        .on_action(move |_: &RevealFocused, _, cx| reveal::answer(place.get(), cx))
        .cursor_pointer()
        .tab_index(0)
        .focus(move |style| ring_style(style, ring))
        .on_key_down(cx.listener(move |view, event: &KeyDownEvent, window, cx| {
            if presses(event) {
                cx.stop_propagation();
                by_key(view, window, cx);
            } else if focus_by_tab(event, window, cx) {
                cx.stop_propagation();
            }
        }))
        // Stopping the press here also keeps gpui from moving the keyboard to the control. One
        // that doesn't act is stopped too, or it would press whatever is behind the control.
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |view, event: &MouseDownEvent, window, cx| {
                cx.stop_propagation();
                if acting.act(event.click_count) {
                    press(view, window, cx);
                }
            }),
        )
}

/// Whether `event` presses a control: Enter or Space alone, once however long it is held.
pub(crate) fn presses(event: &KeyDownEvent) -> bool {
    let key = event.keystroke.key.as_str();
    matches!(key, "enter" | "space") && !event.keystroke.modifiers.modified() && !event.is_held
}
