/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/23 18:18:25.918439
+ Revised: 	2026/12/02 16:35:32.512532
*/

//! How a menu's rows are drawn.

use super::{Check, Heading, Item};
use crate::{
    assets::Icon,
    controls::{Availability, hint, icon},
    theme,
};
use gpui::{AnyElement, Div, SharedString, Stateful, div, prelude::*, px, rgb};

const ITEM_MIN_HEIGHT: f32 = 26.0;
const DOT_SIZE: f32 = 7.0;
const DETAIL_MAX_WIDTH: f32 = 180.0;
const SEPARATOR_HEIGHT: f32 = 1.0;
const LABEL_PADDING_BELOW: f32 = 2.0;

/// The item as drawn, before it is made to respond to the pointer.
pub(super) fn item_row(item: &Item) -> Stateful<Div> {
    theme::row()
        .id(SharedString::from(item.id.clone()))
        .relative()
        .min_h(theme::scaled(ITEM_MIN_HEIGHT))
        .px_2()
        .gap_2()
        .rounded(theme::scaled(theme::RADIUS))
        .text_color(rgb(item_text_color(item.availability)))
        .children(item.checked.map(check_mark))
        .children(item.dot.map(status_dot))
        .child(theme::clipped(item.label.clone()))
        .children(item.detail.clone().map(detail))
        .when_some(item.tooltip.clone(), |row, text| row.tooltip(hint(text)))
}

/// The label colour: the ordinary text, or the muted one for a choice that cannot be picked.
fn item_text_color(availability: Availability) -> u32 {
    let colors = theme::colors();
    match availability {
        Availability::Enabled => colors.text,
        Availability::Disabled => colors.disabled_text,
    }
}

/// Room for a tick, filled only for the current choice so the labels line up.
fn check_mark(check: Check) -> Div {
    div()
        .w(theme::scaled(theme::ICON_SIZE))
        .flex_shrink_0()
        .children((check == Check::Current).then(|| icon(Icon::Check, theme::colors().accent)))
}

fn status_dot(color: u32) -> Div {
    div()
        .size(theme::scaled(DOT_SIZE))
        .rounded_full()
        .flex_shrink_0()
        .bg(rgb(color))
}

fn detail(text: SharedString) -> Div {
    div()
        .flex_shrink_0()
        .max_w(theme::scaled(DETAIL_MAX_WIDTH))
        .overflow_hidden()
        .whitespace_nowrap()
        .text_color(rgb(theme::colors().muted))
        .child(text)
}

pub(super) fn separator() -> AnyElement {
    div()
        .my_1()
        .h(px(SEPARATOR_HEIGHT))
        .bg(rgb(theme::colors().border))
        .into_any_element()
}

pub(super) fn label(text: &str) -> AnyElement {
    div()
        .px_2()
        .pt_1()
        .pb(px(LABEL_PADDING_BELOW))
        .text_size(theme::scaled(theme::TINY_TEXT))
        .text_color(rgb(theme::colors().muted))
        .child(text.to_uppercase())
        .into_any_element()
}

/// A group's name, like a label; greyed when the group can't be used, with a short reason under
/// it and the whole one on hover.
pub(super) fn heading(group: &Heading) -> Stateful<Div> {
    let colors = theme::colors();
    let color = match group.availability {
        Availability::Enabled => colors.muted,
        Availability::Disabled => colors.disabled_text,
    };
    theme::column()
        .id(SharedString::from(group.id.clone()))
        .relative()
        .px_2()
        .pt_1()
        .pb(px(LABEL_PADDING_BELOW))
        .text_size(theme::scaled(theme::TINY_TEXT))
        .text_color(rgb(color))
        .child(group.text.to_uppercase())
        .children(group.note.clone().map(note))
        .when_some(group.tooltip.clone(), |row, text| row.tooltip(hint(text)))
}

/// The muted line under a heading, in the menu's own text size and case.
fn note(text: SharedString) -> Div {
    div()
        .pt(px(LABEL_PADDING_BELOW))
        .text_size(theme::scaled(theme::SMALL_TEXT))
        .text_color(rgb(theme::colors().muted))
        .child(text)
}
