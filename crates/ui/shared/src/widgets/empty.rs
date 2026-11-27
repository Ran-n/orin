// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 12:25:42.852757
//+ Revised: 	2026/11/17 20:25:18.477860
// -----------------------------------------------------------------------------

//! What an empty column or area shows: guidance, an illustration, or its one main action.

use crate::{
    assets::Icon,
    controls::{ControlSpec, Emphasis, icon},
    theme,
};
use gpui::{AnyElement, Context, Window, div, prelude::*, rgb};

/// The icon of an empty column, large enough to read as an illustration.
const EMPTY_ICON_SIZE: f32 = 28.0;
/// The widest an empty column's sentence runs before it wraps.
const EMPTY_TEXT_WIDTH: f32 = 260.0;

/// Muted guidance shown in an empty column.
pub fn empty_hint(text: &'static str) -> AnyElement {
    div()
        .p_3()
        .text_size(theme::scaled(theme::SMALL_TEXT))
        .text_color(rgb(theme::colors().muted))
        .whitespace_normal()
        .child(text)
        .into_any_element()
}

/// An empty column: its icon and a sentence saying what goes here, centred where the content
/// will be.
pub fn empty_state(glyph: Icon, text: &'static str) -> AnyElement {
    let sentence = div()
        .max_w(theme::scaled(EMPTY_TEXT_WIDTH))
        .text_size(theme::scaled(theme::SMALL_TEXT))
        .text_color(rgb(theme::colors().muted))
        .whitespace_normal()
        .text_center()
        .child(text);
    theme::column()
        .size_full()
        .items_center()
        .justify_center()
        .p_4()
        .gap_3()
        .child(icon(glyph, theme::colors().faint).size(theme::scaled(EMPTY_ICON_SIZE)))
        .child(sentence)
        .into_any_element()
}

/// The single main action of an empty area, given its own prominent row.
pub fn primary_action<T: 'static>(
    spec: ControlSpec<'_, '_, T>,
    glyph: Icon,
    label: &'static str,
    action: impl Fn(&mut T, &mut Window, &mut Context<T>) + 'static,
) -> AnyElement {
    div()
        .px_3()
        .pt_3()
        .child(
            spec.emphasis(Emphasis::Primary)
                .icon_text(glyph, label, action),
        )
        .into_any_element()
}
