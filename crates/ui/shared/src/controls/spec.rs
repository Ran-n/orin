/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/16 12:25:40.697496
+ Revised: 	2026/12/02 16:35:30.464650
*/

//! A control's description, and the pressable element built from it.

use super::{
    Availability, Controls, Emphasis, hint,
    keyboard::{self, Presses, Pressing},
    measured,
};
use crate::theme;
use gpui::{AnyElement, Context, Div, SharedString, Stateful, Window, div, prelude::*, px, rgb};
use std::rc::Rc;

/// The least a shrinking control narrows to: a letter or two, "…" and its arrow.
const SHRUNK_MIN_WIDTH: f32 = 56.0;
/// The height of a [`ControlSpec::large`] control at the default text size.
const LARGE_HEIGHT: f32 = 32.0;
/// The padding a large control adds on each side.
const LARGE_EXTRA_PADDING: f32 = 6.0;

/// How wide a control is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Width {
    /// As wide as its content, which is centred.
    Fit,
    /// The available width, with content at the start, as in a list of sections.
    Fill,
    /// As wide as its content while there is room; given less, it narrows and its label ends
    /// with "…", whatever icon follows it staying whole.
    Shrink,
}

/// Everything a control needs besides its content.
pub struct ControlSpec<'a, 'b, T: 'static> {
    pub id: String,
    pub availability: Availability,
    pub emphasis: Emphasis,
    pub tooltip: Option<SharedString>,
    pub width: Width,
    /// Taller, with interface-size text: the main action of an otherwise empty area.
    pub large: bool,
    /// The group whose hover shows the control, when it is transparent at rest.
    pub reveal: Option<SharedString>,
    /// Which presses of a double click act.
    pub presses: Presses,
    pub controls: &'a Controls,
    pub cx: &'a Context<'b, T>,
}

impl<'a, 'b, T: 'static> ControlSpec<'a, 'b, T> {
    pub fn new(id: impl Into<String>, controls: &'a Controls, cx: &'a Context<'b, T>) -> Self {
        Self {
            id: id.into(),
            availability: Availability::Enabled,
            emphasis: Emphasis::Normal,
            tooltip: None,
            width: Width::Fit,
            large: false,
            reveal: None,
            presses: Presses::Each,
            controls,
            cx,
        }
    }

    /// Transparent at rest, shown while the pointer is over the element named `group` (give that
    /// element `.group(group)`) or while the control has the keyboard. It keeps its place and stays
    /// pressable while transparent.
    pub fn revealed_in(mut self, group: impl Into<SharedString>) -> Self {
        self.reveal = Some(group.into());
        self
    }

    /// Whether the control responds; a condition such as "not closing" converts.
    pub fn enabled(mut self, availability: impl Into<Availability>) -> Self {
        self.availability = availability.into();
        self
    }

    pub fn emphasis(mut self, emphasis: Emphasis) -> Self {
        self.emphasis = emphasis;
        self
    }

    /// Fill the available width with content at the start, as in a list of sections.
    pub fn full_width(mut self) -> Self {
        self.width = Width::Fill;
        self
    }

    /// Narrow with the room it is given, its label ending with "…", as a chip in a full row does.
    pub fn shrinks(mut self) -> Self {
        self.width = Width::Shrink;
        self
    }

    /// Only the first press of a double click acts: for a control that answers, stops or removes
    /// something, where the next thing to lose may have taken its place by the second.
    pub fn single_press(mut self) -> Self {
        self.presses = Presses::First;
        self
    }

    pub fn large(mut self) -> Self {
        self.large = true;
        self
    }

    pub fn tooltip(mut self, tooltip: impl Into<SharedString>) -> Self {
        self.tooltip = Some(tooltip.into());
        self
    }

    /// Render `content` as a control that runs `action` when enabled, by the mouse or the keyboard.
    pub(super) fn build(
        self,
        content: AnyElement,
        horizontal_padding: f32,
        action: impl Fn(&mut T, &mut Window, &mut Context<T>) + 'static,
    ) -> AnyElement {
        let (_, foreground, hover) = self.emphasis.colors(self.availability);
        let (availability, presses, cx) = (self.availability, self.presses, self.cx);
        let (_, _, padding) = self.size(horizontal_padding);
        let revealed = self.reveal.is_some();
        let control = self.frame(content, horizontal_padding);
        if availability == Availability::Disabled {
            return control.into_any_element();
        }
        // The ring takes its room from the padding, so a control never changes size. It is in
        // the text's colour, the one sure to stand out from the control's ground. The focus style
        // is set after pressing, so it is the one in effect, and it shows a revealed control too.
        let padding = px((padding - keyboard::RING).max(0.));
        let control = control.hover(move |style| style.bg(rgb(hover)));
        let pressing = Pressing {
            ring: foreground,
            presses,
            press: Rc::new(action),
        };
        keyboard::pressed_by(control, pressing, cx)
            .focus(move |style| {
                let style = keyboard::ring_style(style.px(padding), foreground);
                if revealed { style.opacity(1.) } else { style }
            })
            .into_any_element()
    }

    /// The control's height, text size and horizontal padding.
    fn size(&self, horizontal_padding: f32) -> (f32, f32, f32) {
        if self.large {
            let padding = horizontal_padding + LARGE_EXTRA_PADDING;
            return (LARGE_HEIGHT, theme::TEXT_SIZE, padding);
        }
        (theme::CONTROL_HEIGHT, theme::SMALL_TEXT, horizontal_padding)
    }

    /// The control as drawn, before it is made to respond to the pointer.
    fn frame(self, content: AnyElement, horizontal_padding: f32) -> Stateful<Div> {
        let (background, foreground, _) = self.emphasis.colors(self.availability);
        let (height, text, padding) = self.size(horizontal_padding);
        let shrinks = self.width == Width::Shrink;
        box_for(self.id.clone(), self.width)
            .gap_1()
            .h(theme::scaled(height))
            .min_w(theme::scaled(height))
            .px(px(padding))
            .when(!shrinks, |control| control.flex_shrink_0())
            .when(shrinks, |control| {
                control
                    .overflow_hidden()
                    .min_w(theme::scaled(SHRUNK_MIN_WIDTH))
            })
            .rounded(theme::scaled(theme::RADIUS))
            .when_some(background, |control, color| control.bg(rgb(color)))
            .text_color(rgb(foreground))
            .text_size(theme::scaled(text))
            .whitespace_nowrap()
            .child(content)
            .child(measured(self.id, self.availability, self.controls))
            .when_some(self.tooltip, |control, text| control.tooltip(hint(text)))
            .when_some(self.reveal, |control, group| {
                reveal_on_hover(control, group)
            })
    }
}

/// Transparent at rest; shown while the element named `group` is hovered.
fn reveal_on_hover(control: Stateful<Div>, group: SharedString) -> Stateful<Div> {
    control
        .opacity(0.)
        .group_hover(group, |style| style.opacity(1.))
}

/// The control's box: its content in a row, as wide as `width` says.
fn box_for(id: String, width: Width) -> Stateful<Div> {
    let control = div()
        .id(SharedString::from(id))
        .relative()
        .flex()
        .items_center();
    match width {
        Width::Fill => control.w_full().justify_start(),
        Width::Fit | Width::Shrink => control.justify_center(),
    }
}
