// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 13:47:19.068498
//+ Revised: 	2026/11/27 01:04:13.262144
// -----------------------------------------------------------------------------

//! The lines between regions, and the drawer's top edge: each resizes what is beside it.

use super::resizing::{Divider, DividerPress, RegionDrag};
use crate::{
    controls::{Availability, measured},
    shared::SharedAccess,
    theme,
    workspace::Workspace,
};
use gpui::{
    AnyElement, App, Context, CursorStyle, Div, MouseButton, MouseDownEvent, SharedString,
    Stateful, Window, div, prelude::*, px, rgb,
};

/// Width of the line drawn down the middle of a divider.
const LINE: f32 = 1.0;
const DRAWER_EDGE_ID: &str = "divider-drawer";

/// Whether a line is resizing what is beside it now, which highlights it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum EdgeLook {
    Dragged,
    Resting,
}

/// A condition such as "this drag resizes a neighbour" reads as whether the line is dragged.
impl From<bool> for EdgeLook {
    fn from(dragged: bool) -> Self {
        if dragged {
            Self::Dragged
        } else {
            Self::Resting
        }
    }
}

impl Workspace {
    /// The divider; enabled when one of the regions beside it has a width of its own.
    pub(super) fn divider(
        &self,
        divider: Divider,
        availability: Availability,
        cx: &Context<Self>,
    ) -> AnyElement {
        let Divider { left, right } = divider;
        let id = format!("divider-{}-{}", left.key(), right.key());
        let look = EdgeLook::from(self.drag.is_some_and(|drag| drag.moves(divider)));
        self.column_edge(id, look, availability)
            .when(availability.is_enabled(), |element| {
                element.on_mouse_down(MouseButton::Left, press_divider_listener(divider, cx))
            })
            .into_any_element()
    }

    /// A vertical line between two columns, highlighted while it resizes one of them.
    fn column_edge(&self, id: String, look: EdgeLook, availability: Availability) -> Stateful<Div> {
        div()
            .id(SharedString::from(id.clone()))
            .relative()
            .w(px(theme::DIVIDER_WIDTH))
            .h_full()
            .flex_shrink_0()
            .flex()
            .justify_center()
            .bg(rgb(theme::colors().background))
            .child(div().w(px(LINE)).h_full().bg(rgb(line_color(look))))
            .child(measured(id, availability, &self.controls))
            .when(availability.is_enabled(), |element| {
                element
                    .cursor(CursorStyle::ResizeLeftRight)
                    .hover(|style| style.bg(rgb(theme::colors().hover)))
            })
    }

    /// The drawer's top edge: drag it to change the drawer's height.
    /// It rests while Orin closes, as the dividers and grips do.
    pub(super) fn drawer_edge(&self, cx: &Context<Self>) -> AnyElement {
        let look = EdgeLook::from(matches!(self.drag, Some(RegionDrag::Drawer { .. })));
        let availability = Availability::from(!self.closing(cx));
        drawer_rule(look, availability)
            .child(measured(DRAWER_EDGE_ID, availability, &self.controls))
            .when(availability.is_enabled(), |edge| {
                edge.on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|view, event: &MouseDownEvent, _, cx| {
                        view.press_drawer_edge(event, cx)
                    }),
                )
            })
            .into_any_element()
    }
}

/// The press that starts a resize of `divider`.
fn press_divider_listener(
    divider: Divider,
    cx: &Context<Workspace>,
) -> impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static {
    cx.listener(move |view, event: &MouseDownEvent, window, cx| {
        let press = DividerPress {
            divider,
            x: event.position.x.into(),
        };
        view.press_divider(press, window, cx)
    })
}

/// The drawer's top edge as drawn: a thin line, highlighted while it resizes the drawer, and
/// offering a resize only while `availability` is enabled.
fn drawer_rule(look: EdgeLook, availability: Availability) -> Stateful<Div> {
    div()
        .id(DRAWER_EDGE_ID)
        .relative()
        .w_full()
        .h(px(theme::DIVIDER_WIDTH))
        .flex_shrink_0()
        .flex()
        .flex_col()
        .justify_center()
        .bg(rgb(theme::colors().background))
        .when(availability.is_enabled(), |edge| {
            edge.cursor(CursorStyle::ResizeUpDown)
                .hover(|style| style.bg(rgb(theme::colors().hover)))
        })
        .child(div().h(px(LINE)).w_full().bg(rgb(line_color(look))))
}

/// The line is highlighted while it resizes one of its neighbours.
fn line_color(look: EdgeLook) -> u32 {
    let colors = theme::colors();
    match look {
        EdgeLook::Dragged => colors.accent,
        EdgeLook::Resting => colors.border,
    }
}
