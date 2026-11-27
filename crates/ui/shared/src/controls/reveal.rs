// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/23 19:40:31.229660
//+ Revised: 	2026/11/24 11:25:47.366605
// -----------------------------------------------------------------------------

//! Bringing the control Tab reached into view. gpui scrolls only for the wheel, so without this
//! the keyboard could be on a control past the edge of its scrolling area, out of sight.
//!
//! Tab sends [`RevealFocused`] to the control that got the keyboard. The control answers with
//! where it is, and each scrolling area around it, innermost first, scrolls just enough to show
//! it. Only Tab sends it: a press of the mouse is on something already in view, and the page
//! must not move under the pointer.

use gpui::{
    App, Bounds, Div, Global, InteractiveElement, IntoElement, ListState, Pixels, ScrollHandle,
    Stateful, StatefulInteractiveElement, Styled, Window, actions, canvas, point, px,
};
use std::{cell::Cell, rc::Rc};

actions!(orin_controls, [RevealFocused]);

/// The room kept between a revealed control and the edge of its area, in logical pixels.
const MARGIN: f32 = 8.0;

/// Where the control being revealed is, once it has answered.
#[derive(Default)]
struct Revealing(Option<Bounds<Pixels>>);

impl Global for Revealing {}

/// Ask the control that has just got the keyboard to come into view.
pub(super) fn reveal_focused(window: &mut Window, cx: &mut App) {
    // A control that doesn't answer must not be taken to be where the last one was.
    cx.set_global(Revealing::default());
    window.dispatch_action(Box::new(RevealFocused), cx);
}

/// Answer [`RevealFocused`] with `bounds`, unless a control inside this one already has, and
/// pass it on to the areas around.
pub(crate) fn answer(bounds: Bounds<Pixels>, cx: &mut App) {
    cx.propagate();
    let revealing = cx.default_global::<Revealing>();
    revealing.0 = revealing.0.or(Some(bounds));
}

/// Where a control was last drawn.
#[derive(Clone, Default)]
pub(crate) struct Place(Rc<Cell<Bounds<Pixels>>>);

impl Place {
    pub(crate) fn set(&self, bounds: Bounds<Pixels>) {
        self.0.set(bounds);
    }

    pub(crate) fn get(&self) -> Bounds<Pixels> {
        self.0.get()
    }

    /// An invisible child that keeps this the place of the element it is in.
    pub(super) fn tracker(&self) -> impl IntoElement + use<> {
        let place = self.0.clone();
        canvas(move |bounds, _, _| place.set(bounds), |_, _, _, _| {})
            .absolute()
            .inset_0()
    }
}

/// Makes `area`, which scrolls vertically, scroll to show a control inside it that Tab reaches.
/// `scroll` is kept by the view that draws it.
pub fn reveals_focus(area: Stateful<Div>, scroll: &ScrollHandle) -> Stateful<Div> {
    let handle = scroll.clone();
    reveals_with(area.track_scroll(scroll), move |control| {
        bring_into_view(control, &handle)
    })
}

/// [`reveals_focus`] for an area that holds the virtual list `state` is of.
pub fn reveals_in_list(area: Stateful<Div>, state: &ListState) -> Stateful<Div> {
    let state = state.clone();
    reveals_with(area, move |control| scroll_list_to(control, &state))
}

/// Makes `area` answer [`RevealFocused`] with `reveal`, which scrolls to show a control and says
/// how far its content moves down.
fn reveals_with(
    area: Stateful<Div>,
    reveal: impl Fn(Bounds<Pixels>) -> Pixels + 'static,
) -> Stateful<Div> {
    area.on_action(move |_: &RevealFocused, window, cx| {
        cx.propagate();
        let Some(control) = cx.try_global::<Revealing>().and_then(|asked| asked.0) else {
            return;
        };
        let moved = reveal(control);
        if moved != px(0.) {
            // An area around this one finds the control where it is about to be.
            let control = control + point(px(0.), moved);
            cx.set_global(Revealing(Some(control)));
            window.refresh();
        }
    })
}

/// Scroll the list `state` is of just enough to show `control`; how far its content moves down.
fn scroll_list_to(control: Bounds<Pixels>, state: &ListState) -> Pixels {
    let offset = state.scroll_px_offset_for_scrollbar().y;
    let wanted = offset + distance(control, state.viewport_bounds());
    let reached = wanted
        .max(-state.max_offset_for_scrollbar().height)
        .min(px(0.));
    state.scroll_by(offset - reached);
    reached - offset
}

/// Scroll `scroll` just enough to show `control`; how far its content moves down.
fn bring_into_view(control: Bounds<Pixels>, scroll: &ScrollHandle) -> Pixels {
    let offset = scroll.offset();
    let wanted = offset.y + distance(control, scroll.bounds());
    let reached = wanted.max(-scroll.max_offset().height).min(px(0.));
    scroll.set_offset(point(offset.x, reached));
    reached - offset.y
}

/// How far down `control` must move to lie inside `area`; its top comes first when it is the
/// taller of the two.
fn distance(control: Bounds<Pixels>, area: Bounds<Pixels>) -> Pixels {
    let to_top = area.top() - (control.top() - px(MARGIN));
    let to_bottom = area.bottom() - (control.bottom() + px(MARGIN));
    if to_top > px(0.) {
        to_top
    } else {
        to_bottom.min(px(0.)).max(to_top)
    }
}

#[cfg(test)]
mod tests {
    use super::distance;
    use gpui::{Bounds, point, px, size};

    fn at(top: f32, height: f32) -> Bounds<gpui::Pixels> {
        Bounds::new(point(px(0.), px(top)), size(px(10.), px(height)))
    }

    #[test]
    fn unit_a_control_moves_only_as_far_as_needed() {
        let area = at(100., 200.);
        assert_eq!(distance(at(150., 20.), area), px(0.), "already in view");
        assert_eq!(distance(at(50., 20.), area), px(58.), "above");
        assert_eq!(distance(at(300., 20.), area), px(-28.), "below");
        assert_eq!(distance(at(290., 400.), area), px(-182.), "too tall");
    }
}
