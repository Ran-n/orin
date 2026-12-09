/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/30 23:45:17.702235
+ Revised: 	2026/12/02 16:35:30.331192
*/

//! A checkbox: a small box, filled with the accent and ticked while on, followed by its label. The
//! whole row is the control, so a click anywhere on it, or Space or Enter while it has the
//! keyboard, toggles it; it reports to the test driver under its id as any control does.

use super::{Availability, ControlSpec, Emphasis};
use crate::{assets::Icon, theme};
use gpui::{AnyElement, Context, Div, SharedString, Window, div, prelude::*, px, rgb, svg};

/// The box's side, at the default text size.
const BOX: f32 = 14.0;
/// The tick's side inside the box.
const TICK: f32 = 10.0;
/// The room between the box and its label.
const GAP: f32 = 8.0;
/// The room on each side of the row, which the focus ring takes when it has the keyboard.
const PADDING: f32 = 4.0;

/// Whether a checkbox is ticked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tick {
    On,
    Off,
}

/// A setting that is on reads as a ticked box.
impl From<bool> for Tick {
    fn from(on: bool) -> Self {
        if on { Self::On } else { Self::Off }
    }
}

impl<T: 'static> ControlSpec<'_, '_, T> {
    /// A checkbox labelled `label`, ticked while `tick` is on, that runs `toggle` when pressed.
    /// The row carries no fill at rest; hovering it shades it, as any quiet control.
    pub fn checkbox(
        mut self,
        tick: impl Into<Tick>,
        label: impl Into<SharedString>,
        toggle: impl Fn(&mut T, &mut Window, &mut Context<T>) + 'static,
    ) -> AnyElement {
        self.emphasis = Emphasis::Ghost;
        let content = theme::row()
            .gap(theme::scaled(GAP))
            .child(check_box(tick.into(), self.availability))
            .child(label_text(label.into(), self.availability))
            .into_any_element();
        self.build(content, PADDING, toggle)
    }
}

/// The box: empty on the window's ground while off, filled with the accent and ticked while on,
/// and dimmed, border and fill alike, while the checkbox is disabled.
fn check_box(tick: Tick, availability: Availability) -> Div {
    let colors = theme::colors();
    let (border, fill, mark) = match (availability, tick) {
        (Availability::Enabled, Tick::On) => (colors.accent, Some(colors.accent), colors.on_accent),
        // The hairline colour vanishes on a panel, so an empty box is drawn a step stronger.
        (Availability::Enabled, Tick::Off) => {
            (colors.faint, Some(colors.background), colors.on_accent)
        }
        (Availability::Disabled, _) => (
            colors.disabled_text,
            Some(colors.disabled_bg),
            colors.disabled_text,
        ),
    };
    div()
        .flex()
        .items_center()
        .justify_center()
        .flex_shrink_0()
        .size(theme::scaled(BOX))
        .rounded(theme::scaled(3.))
        .border_1()
        .border_color(rgb(border))
        .when_some(fill, |shape, fill| shape.bg(rgb(fill)))
        .when(tick == Tick::On, |shape| {
            shape.child(
                svg()
                    .path(Icon::Check.path())
                    .size(theme::scaled(TICK))
                    .text_color(rgb(mark)),
            )
        })
}

/// The label in the interface's text size: the text colour, or the disabled one.
fn label_text(label: SharedString, availability: Availability) -> Div {
    let colors = theme::colors();
    let color = if availability.is_enabled() {
        colors.text
    } else {
        colors.disabled_text
    };
    div()
        .text_size(theme::scaled(theme::TEXT_SIZE))
        .text_color(rgb(color))
        .child(label)
}

/// A checkbox, its box lined up with the column's edge, with the sentence that explains it under
/// its label, lined up with the label rather than the box, and anything else that belongs to it (such as a status line) under that.
pub fn checkbox_with_help(
    checkbox: AnyElement,
    help: impl Into<SharedString>,
    below: Vec<AnyElement>,
) -> Div {
    let help = div()
        .w_full()
        .whitespace_normal()
        .text_size(theme::scaled(theme::SMALL_TEXT))
        .text_color(rgb(theme::colors().muted))
        .child(help.into());
    theme::column()
        .w_full()
        .gap(px(2.))
        // The row's padding hangs left of the column, so the box lines up with the text around it.
        .child(div().flex().ml(px(-PADDING)).child(checkbox))
        .child(
            theme::column()
                .w_full()
                .gap_2()
                .pl(theme::scaled(BOX + GAP))
                .child(help)
                .children(below),
        )
}
