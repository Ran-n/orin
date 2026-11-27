// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/15 21:45:51.342001
//+ Revised: 	2026/11/27 02:04:48.210440
// -----------------------------------------------------------------------------

//! Settings › Appearance: the card that previews a theme and chooses it.

use super::selection::Selection;
use crate::shared::SharedAccess;
use crate::{
    assets::Icon,
    controls::{Availability, icon, measured, pressable},
    settings_page::SettingsPage,
    theme,
};
use gpui::{AnyElement, Context, Div, SharedString, Stateful, div, prelude::*, px, rgb};
use orin_settings::Theme;
use std::rc::Rc;

impl SettingsPage {
    pub(super) fn theme_card(&self, choice: Theme, cx: &Context<Self>) -> AnyElement {
        let selection = Selection::from(self.settings(cx).appearance.theme == choice);
        let id = format!("theme-{}", choice.key());
        let card = card_frame(&id, selection)
            .child(theme_preview(theme::palette(choice)))
            .child(theme_name(choice, selection))
            .child(measured(id, !self.closing(cx), &self.controls));
        choosable(
            card,
            Availability::from(!self.closing(cx)),
            move |view, cx| view.choose_theme(choice, cx),
            cx,
        )
        .into_any_element()
    }
}

/// How much of an unavailable card shows: its preview and name stay readable, plainly dimmed.
pub(super) const DISABLED_OPACITY: f32 = theme::DISABLED_OPACITY;

/// A card that chooses when pressed, by the mouse or the keyboard, while `availability` is enabled (the page isn't closing);
/// `choose` runs on the press.
pub(super) fn choosable(
    card: Stateful<Div>,
    availability: Availability,
    choose: impl Fn(&mut SettingsPage, &mut Context<SettingsPage>) + 'static,
    cx: &Context<SettingsPage>,
) -> Stateful<Div> {
    if !availability.is_enabled() {
        // Dimmed like any unavailable control, with no hover that offers a press.
        return card
            .bg(rgb(theme::colors().disabled_bg))
            .opacity(DISABLED_OPACITY);
    }
    let ring = theme::colors().text;
    // GPUI takes one hover style per element, so only a card that can be pressed gets it.
    let card = card.hover(|style| style.bg(rgb(theme::colors().hover)));
    pressable(card, ring, cx, Rc::new(move |view, _, cx| choose(view, cx)))
}

/// A card around a preview and its name, outlined in the accent colour when selected.
pub(super) fn card_frame(id: &str, selection: Selection) -> Stateful<Div> {
    let current = theme::colors();
    div()
        .id(SharedString::from(id.to_owned()))
        .relative()
        .w(theme::scaled(150.))
        .flex()
        .flex_col()
        .gap_2()
        .p_2()
        .rounded(theme::scaled(theme::RADIUS + 2.))
        .border_2()
        .border_color(rgb(outline_colour(selection)))
        .bg(rgb(current.panel))
}

/// The accent when selected, otherwise the plain border colour.
fn outline_colour(selection: Selection) -> u32 {
    let current = theme::colors();
    if selection.is_selected() {
        current.accent
    } else {
        current.border
    }
}

/// A miniature window in `palette`'s colours: lines of text, three accents, and a panel.
fn theme_preview(palette: &theme::Palette) -> Div {
    theme::column()
        .h(theme::scaled(62.))
        .p_2()
        .gap_1()
        .rounded(theme::scaled(theme::RADIUS))
        .bg(rgb(palette.background))
        .border_1()
        .border_color(rgb(palette.border))
        .child(swatch(palette.text, 70.))
        .child(swatch(palette.muted, 96.))
        .child(swatch_row(palette))
        .child(div().flex_1())
        .child(swatch(palette.panel, 110.))
}

/// The accent, walnut and error swatches side by side.
fn swatch_row(palette: &theme::Palette) -> Div {
    theme::row()
        .gap_1()
        .child(swatch(palette.accent, 30.))
        .child(swatch(palette.walnut, 22.))
        .child(swatch(palette.error, 14.))
}

fn swatch(color: u32, width: f32) -> Div {
    div()
        .h(theme::scaled(6.))
        .w(theme::scaled(width))
        .rounded(px(2.))
        .bg(rgb(color))
}

fn theme_name(choice: Theme, selection: Selection) -> Div {
    let current = theme::colors();
    let selected = selection.is_selected();
    theme::row()
        .gap_1()
        .text_size(theme::scaled(theme::SMALL_TEXT))
        .text_color(rgb(if selected {
            current.text
        } else {
            current.soft_text
        }))
        .child(theme::clipped(choice.label()))
        .when(selected, |row| row.child(icon(Icon::Check, current.accent)))
}
