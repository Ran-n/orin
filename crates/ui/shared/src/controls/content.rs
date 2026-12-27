/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/16 12:25:40.485803
+ Revised: 	2026/12/27 03:52:11.142055
*/

//! What a control shows: a label, an icon, or the two together.

use super::{ControlSpec, Emphasis, Width, agent_color, agent_icon, icon};
use crate::{assets::Icon, theme};
use gpui::{AnyElement, Context, SharedString, Window, div, prelude::*};
use orin_agents::Provider;

const TEXT_PADDING: f32 = 8.0;
const ICON_TEXT_PADDING: f32 = 7.0;
/// An icon-only control is a square: its minimum width already centres the icon.
const ICON_PADDING: f32 = 0.0;

/// A label that ends with "…" when the control narrows, then an icon that always stays whole.
fn shrinking_pair(label: SharedString, glyph: impl IntoElement) -> AnyElement {
    div()
        .flex()
        .items_center()
        .gap_1()
        .min_w_0()
        .overflow_hidden()
        .child(theme::ellipsized(label))
        .child(div().flex().flex_shrink_0().child(glyph))
        .into_any_element()
}

/// Two pieces of content side by side.
fn pair(first: impl IntoElement, second: impl IntoElement) -> AnyElement {
    div()
        .flex()
        .items_center()
        .gap_1()
        .child(first)
        .child(second)
        .into_any_element()
}

impl<T: 'static> ControlSpec<'_, '_, T> {
    pub fn text(
        self,
        label: impl Into<SharedString>,
        action: impl Fn(&mut T, &mut Window, &mut Context<T>) + 'static,
    ) -> AnyElement {
        let content = div().child(label.into()).into_any_element();
        self.build(content, TEXT_PADDING, action)
    }

    /// An icon-only control; a normal one is drawn as a ghost so toolbars stay quiet.
    pub fn icon(
        mut self,
        glyph: Icon,
        action: impl Fn(&mut T, &mut Window, &mut Context<T>) + 'static,
    ) -> AnyElement {
        if self.emphasis == Emphasis::Normal {
            self.emphasis = Emphasis::Ghost;
        }
        let color = self.emphasis.foreground(self.availability);
        self.build(icon(glyph, color).into_any_element(), ICON_PADDING, action)
    }

    /// A control showing `content` of its own, sized as an icon is, such as the account's avatar.
    pub fn element(
        self,
        content: AnyElement,
        action: impl Fn(&mut T, &mut Window, &mut Context<T>) + 'static,
    ) -> AnyElement {
        self.build(content, ICON_PADDING, action)
    }

    pub fn icon_text(
        self,
        glyph: Icon,
        label: impl Into<SharedString>,
        action: impl Fn(&mut T, &mut Window, &mut Context<T>) + 'static,
    ) -> AnyElement {
        let color = self.emphasis.foreground(self.availability);
        let content = pair(icon(glyph, color), label.into());
        self.build(content, ICON_TEXT_PADDING, action)
    }

    /// A label followed by an icon, as a drop-down shows its current value and a chevron. A
    /// control that [shrinks](ControlSpec::shrinks) cuts the label with "…", never the icon.
    pub fn text_icon(
        self,
        label: impl Into<SharedString>,
        glyph: Icon,
        action: impl Fn(&mut T, &mut Window, &mut Context<T>) + 'static,
    ) -> AnyElement {
        let color = self.enabled_or_dimmed(theme::colors().muted);
        let (label, glyph) = (label.into(), icon(glyph, color));
        let content = match self.width {
            Width::Shrink => shrinking_pair(label, glyph),
            Width::Fit | Width::Fill => pair(label, glyph),
        };
        self.build(content, TEXT_PADDING, action)
    }

    /// A drop-down whose current value has a picture of its own, such as a language's flag.
    pub fn picture_drop_down(
        self,
        picture: impl IntoElement,
        label: impl Into<SharedString>,
        action: impl Fn(&mut T, &mut Window, &mut Context<T>) + 'static,
    ) -> AnyElement {
        let color = self.enabled_or_dimmed(theme::colors().muted);
        let label = pair(picture, label.into());
        let arrow = icon(Icon::ChevronDown, color);
        self.build(pair(label, arrow), TEXT_PADDING, action)
    }

    /// An agent's logo in its brand colour, alone or before `label`.
    pub fn agent_text(
        self,
        provider: Provider,
        label: impl Into<SharedString>,
        action: impl Fn(&mut T, &mut Window, &mut Context<T>) + 'static,
    ) -> AnyElement {
        let logo = icon(
            agent_icon(provider),
            self.enabled_or_dimmed(agent_color(provider)),
        );
        let label: SharedString = label.into();
        if label.is_empty() {
            return self.build(logo.into_any_element(), ICON_PADDING, action);
        }
        self.build(pair(logo, label), ICON_TEXT_PADDING, action)
    }

    /// `color` on an enabled control, the disabled text colour otherwise.
    fn enabled_or_dimmed(&self, color: u32) -> u32 {
        if self.availability.is_enabled() {
            color
        } else {
            theme::colors().disabled_text
        }
    }
}
