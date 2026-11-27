// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/15 21:40:54.933420
//+ Revised: 	2026/11/27 00:13:37.291407
// -----------------------------------------------------------------------------

//! Settings › Appearance: the picker that chooses the interface or the code font.

use super::{FontSlot, selection::Selection};
use crate::shared::SharedAccess;
use crate::{
    assets::Icon,
    controls::{
        Availability, ControlSpec, Emphasis, Press, RING, icon, measured, pressable, reveals_focus,
    },
    settings_page::SettingsPage,
    theme,
};
use gpui::{AnyElement, Context, Div, SharedString, Stateful, div, prelude::*, px, rgb};
use std::rc::Rc;

/// A row's side padding (`px_2`) at the default text size.
const ROW_PADDING: f32 = 8.0;
const FONT_SAMPLE: &str = "The quick brown fox jumps over the lazy dog · 0O 1lI {}[]";

/// One row of a font list: the slot it chooses for, the font `name` (the system default when
/// `None`), and whether it is the chosen one.
struct FontOption<'a> {
    slot: FontSlot,
    name: Option<&'a str>,
    selection: Selection,
}

impl SettingsPage {
    /// The button that opens `slot`'s list, the list while open, and a sample in the font.
    pub(super) fn font_picker_control(&self, slot: FontSlot, cx: &Context<Self>) -> AnyElement {
        let chosen = slot.chosen(&self.settings(cx).appearance);
        let open = self.font_picker == Some(slot);
        theme::column()
            .gap_2()
            .child(
                div()
                    .flex()
                    .child(self.font_picker_toggle(slot, chosen, cx)),
            )
            .children(open.then(|| self.font_list(slot, chosen, cx)))
            .child(font_sample(chosen.unwrap_or(slot.system_font())))
            .into_any_element()
    }

    fn font_picker_toggle(
        &self,
        slot: FontSlot,
        chosen: Option<&str>,
        cx: &Context<Self>,
    ) -> AnyElement {
        let shown = chosen.map_or_else(|| slot.system_default_label(), str::to_owned);
        ControlSpec::new(format!("font-{}-toggle", slot.key()), &self.controls, cx)
            .enabled(!self.closing(cx))
            .emphasis(if self.font_picker == Some(slot) {
                Emphasis::Selected
            } else {
                Emphasis::Normal
            })
            .tooltip(format!("Choose the {} font", slot.key()))
            .text_icon(shown, Icon::ChevronDown, move |view, _, cx| {
                view.toggle_font_picker(slot, cx)
            })
    }

    /// The system default, then every installed font; a chosen font that is gone is said so.
    fn font_list(&self, slot: FontSlot, chosen: Option<&str>, cx: &Context<Self>) -> Stateful<Div> {
        let names = self.font_names.as_deref().unwrap_or_default();
        let system_default = FontOption {
            slot,
            name: None,
            selection: Selection::from(chosen.is_none()),
        };
        reveals_focus(font_list_box(slot), &self.font_scroll)
            .child(self.font_option(system_default, cx))
            .children(self.font_names.is_none().then(loading_row))
            .children(self.missing_font(chosen).map(missing_row))
            .children(names.iter().map(|name| {
                let option = FontOption {
                    slot,
                    name: Some(name),
                    selection: Selection::from(chosen == Some(name.as_str())),
                };
                self.font_option(option, cx)
            }))
    }

    /// What to say of the chosen font when it is no longer installed; nothing while the installed
    /// fonts are still being read.
    pub(super) fn missing_font(&self, chosen: Option<&str>) -> Option<String> {
        missing_font_label(chosen, self.font_names.as_deref()?)
    }

    /// One row of a font list, which chooses its font when pressed.
    fn font_option(&self, option: FontOption, cx: &Context<Self>) -> Stateful<Div> {
        let FontOption {
            slot,
            name,
            selection,
        } = option;
        let id = option_id(slot, name);
        let label = name.map_or_else(|| slot.system_default_label(), str::to_owned);
        let value = name.map(str::to_owned);
        let available = Availability::from(!self.closing(cx));
        let row = font_option_row(&id, selection)
            .child(theme::clipped(label))
            .child(measured(id, available, &self.controls));
        if !available.is_enabled() {
            // Nothing is chosen while Orin closes; the row is dimmed like any unavailable control.
            return row.opacity(super::theme_card::DISABLED_OPACITY);
        }
        let choose: Press<Self> = Rc::new(move |page, _, cx| {
            page.choose_font(slot, value.clone(), cx);
        });
        pressable(row, theme::colors().text, cx, choose)
    }
}

/// The element id of one row: per font name, or one for the system default.
fn option_id(slot: FontSlot, name: Option<&str>) -> String {
    match name {
        Some(name) => format!("font-{}-option:{name}", slot.key()),
        None => format!("font-{}-default", slot.key()),
    }
}

/// The chosen font's line in the list when the list doesn't offer it, so the list says why. It
/// may not be installed, or be one the list leaves out because GPUI names it either way.
pub(super) fn missing_font_label(chosen: Option<&str>, names: &[String]) -> Option<String> {
    chosen
        .filter(|chosen| !names.iter().any(|name| name == chosen))
        .map(|name| format!("{name} (not available)"))
}

/// The box a font list sits in: bordered, scrolling, and raised above the page.
fn font_list_box(slot: FontSlot) -> Stateful<Div> {
    let colors = theme::colors();
    div()
        .id(SharedString::from(format!("font-{}-list", slot.key())))
        .max_h(theme::scaled(260.))
        .overflow_y_scroll()
        .py_1()
        .rounded(theme::scaled(theme::RADIUS))
        .border_1()
        .border_color(rgb(colors.border))
        .bg(rgb(colors.raised))
}

/// An empty row of a font list, ticked when selected.
fn font_option_row(id: &str, selection: Selection) -> Stateful<Div> {
    let colors = theme::colors();
    div()
        .id(SharedString::from(id.to_owned()))
        .relative()
        .h(theme::scaled(theme::ROW_HEIGHT))
        .flex_shrink_0()
        .flex()
        .items_center()
        .gap_2()
        .px_2()
        // The ring takes its room from the padding, so the name stays where it is.
        .focus(|style| style.px(theme::scaled(ROW_PADDING) - px(RING)))
        .when(selection.is_selected(), |row| row.bg(rgb(colors.active)))
        .hover(|style| style.bg(rgb(theme::colors().hover)))
        .child(tick_slot(selection))
}

/// The space at a row's start where the tick sits, drawn only when selected.
fn tick_slot(selection: Selection) -> Div {
    let colors = theme::colors();
    div()
        .w(theme::scaled(theme::ICON_SIZE))
        .flex_shrink_0()
        .children(
            selection
                .is_selected()
                .then(|| icon(Icon::Check, colors.accent)),
        )
}

/// A line of text drawn in `font`, so a choice can be judged before leaving the page.
fn font_sample(font: &str) -> Div {
    let colors = theme::colors();
    div()
        .px_3()
        .py_2()
        .rounded(theme::scaled(theme::RADIUS))
        .bg(rgb(colors.panel))
        .font_family(font.to_owned())
        .text_color(rgb(colors.soft_text))
        .child(FONT_SAMPLE)
}

fn missing_row(label: String) -> Div {
    div()
        .px_2()
        .text_color(rgb(theme::colors().warning))
        .child(label)
}

/// What the list shows in place of the installed fonts while they are being read.
fn loading_row() -> Div {
    div()
        .px_2()
        .text_color(rgb(theme::colors().muted))
        .child("Loading fonts…")
}
