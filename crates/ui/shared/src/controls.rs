// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/11 15:18:28.790673
//+ Revised: 	2026/11/26 06:49:02.526611
// -----------------------------------------------------------------------------

//! Shared compact controls, tooltips, and measured hit rectangles for native UI verification.

mod agent;
mod content;
mod emphasis;
mod keyboard;
#[cfg(all(test, feature = "test-support"))]
mod press_tests;
mod reveal;
#[cfg(all(test, feature = "test-support"))]
mod reveal_tests;
mod scrolling;
mod spec;
#[cfg(all(test, feature = "test-support"))]
mod tests;

pub use agent::{agent_color, agent_icon};
pub use emphasis::Emphasis;
pub(crate) use keyboard::presses;
pub use keyboard::{
    Press, RING, focus_by_tab, move_focus, pressable, pressable_once, tab_moves_focus,
};
pub(crate) use reveal::{Place, answer};
pub use reveal::{RevealFocused, reveals_focus, reveals_in_list};
pub use scrolling::{Extent, Scroll, moved, scroll_for};
pub use spec::{ControlSpec, Width};

use super::{assets::Icon, theme};
use gpui::{
    AnyView, App, Bounds, Context, IntoElement, Pixels, Render, SharedString, Svg, Window, canvas,
    div, prelude::*, px, rgb, svg,
};
use serde::Serialize;
use std::{cell::RefCell, collections::BTreeMap, rc::Rc};

/// A rectangle this thin is clipped away, not a control on screen.
const MIN_VISIBLE: f32 = 1.0;
/// Losing no more than this much of a control's width is rounding, not clipping.
const CLIPPED: f32 = 1.0;

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ControlBounds {
    pub id: String,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub enabled: bool,
    /// Part of its width lies outside what clips it, so it isn't drawn whole.
    pub clipped_x: bool,
}

pub type Controls = Rc<RefCell<BTreeMap<String, ControlBounds>>>;

/// Whether a control responds to the pointer now, or is drawn dimmed and ignores it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Availability {
    Enabled,
    Disabled,
}

impl Availability {
    pub fn is_enabled(self) -> bool {
        self == Self::Enabled
    }
}

/// A condition such as "not closing" reads as whether the control is enabled.
impl From<bool> for Availability {
    fn from(enabled: bool) -> Self {
        if enabled {
            Self::Enabled
        } else {
            Self::Disabled
        }
    }
}

/// Records the visible rectangle of the enclosing element under `id`, for the UI test driver.
pub fn measured(
    id: impl Into<String>,
    availability: impl Into<Availability>,
    controls: &Controls,
) -> impl IntoElement {
    let id = id.into();
    let availability = availability.into();
    let controls = controls.clone();
    canvas(
        move |bounds, window, _| {
            record((&id, availability), bounds, &controls, window);
        },
        |_, _, _, _| {},
    )
    .absolute()
    .inset_0()
}

/// Records the visible part of `bounds` under an id, unless it is too thin to be a control on
/// screen.
pub(crate) fn record(
    (id, availability): (&str, Availability),
    bounds: Bounds<Pixels>,
    controls: &Controls,
    window: &Window,
) {
    if let Some(visible) = visible_rect(bounds, window) {
        let mut measured = control_bounds(id, availability, visible);
        measured.clipped_x = visible.size.width < bounds.size.width - px(CLIPPED);
        controls.borrow_mut().insert(id.to_owned(), measured);
    }
}

/// The part of `bounds` inside the window's content mask, or `None` when it is too thin to see.
fn visible_rect(bounds: Bounds<Pixels>, window: &Window) -> Option<Bounds<Pixels>> {
    let visible = bounds.intersect(&window.content_mask().bounds);
    if visible.size.width <= px(MIN_VISIBLE) || visible.size.height <= px(MIN_VISIBLE) {
        return None;
    }
    Some(visible)
}

fn control_bounds(id: &str, availability: Availability, visible: Bounds<Pixels>) -> ControlBounds {
    ControlBounds {
        id: id.to_owned(),
        x: visible.origin.x.into(),
        y: visible.origin.y.into(),
        width: visible.size.width.into(),
        height: visible.size.height.into(),
        enabled: availability.is_enabled(),
        clipped_x: false,
    }
}

pub fn icon(icon: Icon, color: u32) -> Svg {
    svg()
        .path(icon.path())
        .size(theme::scaled(theme::ICON_SIZE))
        .flex_shrink_0()
        .text_color(rgb(color))
}

/// A hint with a longer line than this is given [`HINT_WIDTH`] and wraps, or it would run off the
/// window.
const HINT_LINE: usize = 80;
const HINT_WIDTH: f32 = 480.0;

/// A hover hint: what an icon-only control does and its shortcut, or text that was cut short.
struct Tooltip(SharedString);

impl Tooltip {
    fn is_long(&self) -> bool {
        self.0.lines().any(|line| line.chars().count() > HINT_LINE)
    }
}

impl Render for Tooltip {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .when(self.is_long(), |hint| hint.w(theme::scaled(HINT_WIDTH)))
            .px_2()
            .py_1()
            .rounded(theme::scaled(theme::RADIUS))
            .bg(rgb(theme::colors().active))
            .border_1()
            .border_color(rgb(theme::colors().border))
            .text_size(theme::scaled(theme::SMALL_TEXT))
            .text_color(rgb(theme::colors().text))
            .font_family(theme::interface_font())
            .child(self.0.clone())
    }
}

/// A tooltip builder for any stateful element.
pub fn hint(text: impl Into<SharedString>) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
    let text = text.into();
    move |_, cx| cx.new(|_| Tooltip(text.clone())).into()
}
