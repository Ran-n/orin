/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 03:23:04.866410
+ Revised: 	2026/12/27 05:07:06.318900
*/

//! Settings › Appearance: the language, chosen from a list that shows each one as its flag and its
//! own name. A choice changes every window at once and is kept on this computer.

use super::{SettingsPage, selection::Selection, setting};
use crate::{
    assets::{Icon, flag},
    controls::{Availability, ControlSpec, Emphasis, Press, RING, icon, measured, pressable},
    shared::SharedAccess,
    texts, theme,
};
use gpui::{AnyElement, Context, Div, SharedString, Stateful, Window, div, prelude::*, px, rgb};
use orin_i18n::{Language, common};
use std::rc::Rc;

const LIST_WIDTH: f32 = 180.0;
/// A row's side padding (`px_2`) at the default text size.
const ROW_PADDING: f32 = 8.0;

impl SettingsPage {
    /// Show everything in `language`, and remember it. Not once Orin quits: the final save has its
    /// copy of the settings.
    pub fn choose_language(&mut self, language: Language, cx: &mut Context<Self>) {
        if self.closing(cx) {
            return;
        }
        self.languages_open = false;
        if self.settings(cx).language != Some(language) || orin_i18n::current() != language {
            self.shared.as_mut(cx).settings.language = Some(language);
            orin_i18n::set_current(language);
            tracing::info!(target: "orin::settings", language = language.code(), "Language changed");
            self.changed(cx);
            // Every window, a chat's too, says its texts again.
            cx.refresh_windows();
        }
        cx.notify();
    }

    /// Escape closes the open list first, then the page.
    pub(super) fn escape(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.languages_open {
            self.close_languages(cx);
            return;
        }
        self.close(window, cx);
    }

    fn close_languages(&mut self, cx: &mut Context<Self>) {
        self.languages_open = false;
        cx.notify();
    }

    pub(super) fn language_setting(&self, cx: &Context<Self>) -> AnyElement {
        // As wide as the list, so a press beside it is one outside; the button is inside, or the
        // press that closes the list would open it again.
        let control = theme::column()
            .id("language")
            .w(theme::scaled(LIST_WIDTH))
            .gap_2()
            .on_mouse_down_out(cx.listener(|page, _, _, cx| {
                if page.languages_open {
                    page.close_languages(cx);
                }
            }))
            .child(div().flex().child(self.language_button(cx)))
            .children(self.languages_open.then(|| self.language_list(cx)));
        setting(
            common::language(),
            texts::language::kept(),
            control.into_any_element(),
        )
    }

    /// The language in use: its flag, its name and an arrow.
    fn language_button(&self, cx: &Context<Self>) -> AnyElement {
        let current = orin_i18n::current();
        let emphasis = if self.languages_open {
            Emphasis::Selected
        } else {
            Emphasis::Normal
        };
        ControlSpec::new("language-toggle", &self.controls, cx)
            .enabled(!self.closing(cx))
            .emphasis(emphasis)
            .tooltip(format!("{}: {}", common::language(), current.name()))
            .picture_drop_down(flag(current), current.name(), |page, _, cx| {
                page.languages_open = !page.languages_open;
                page.font_picker = None;
                cx.notify();
            })
    }

    /// Every language, the one in use ticked.
    fn language_list(&self, cx: &Context<Self>) -> Stateful<Div> {
        let colors = theme::colors();
        div()
            .id("language-list")
            .py_1()
            .rounded(theme::scaled(theme::RADIUS))
            .border_1()
            .border_color(rgb(colors.border))
            .bg(rgb(colors.raised))
            .children(Language::ALL.map(|language| self.language_row(language, cx)))
    }

    fn language_row(&self, language: Language, cx: &Context<Self>) -> Stateful<Div> {
        let selection = Selection::from(orin_i18n::current() == language);
        let id = format!("language-{}", language.code());
        let row = language_row_box(&id, selection)
            .child(flag(language))
            .child(theme::clipped(language.name()))
            .child(measured(id, Availability::Enabled, &self.controls));
        let choose: Press<Self> = Rc::new(move |page, window, cx| {
            page.choose_language(language, cx);
            window.focus(&page.focus);
        });
        pressable(row, theme::colors().text, cx, choose)
    }
}

/// An empty row of the list, ticked when it is the language in use.
fn language_row_box(id: &str, selection: Selection) -> Stateful<Div> {
    let colors = theme::colors();
    let tick = selection
        .is_selected()
        .then(|| icon(Icon::Check, colors.accent));
    div()
        .id(SharedString::from(id.to_owned()))
        .relative()
        .h(theme::scaled(theme::ROW_HEIGHT))
        .flex()
        .items_center()
        .gap_2()
        .px_2()
        // The ring takes its room from the padding, so the name stays where it is.
        .focus(|style| style.px(theme::scaled(ROW_PADDING) - px(RING)))
        .when(selection.is_selected(), |row| row.bg(rgb(colors.active)))
        .hover(|style| style.bg(rgb(theme::colors().hover)))
        .child(
            div()
                .w(theme::scaled(theme::ICON_SIZE))
                .flex_shrink_0()
                .children(tick),
        )
}
