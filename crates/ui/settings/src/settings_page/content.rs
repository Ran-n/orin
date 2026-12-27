/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/17 12:23:29.329322
+ Revised: 	2026/12/27 04:09:32.966380
*/

//! The page itself: the section list beside the open section, with its heading and settings.

use super::{SettingsPage, navigation};
use crate::{
    CloseSettings,
    assets::Icon,
    controls::{ControlSpec, reveals_focus, tab_moves_focus},
    shared::SharedAccess,
    texts::page as texts,
    theme,
    widgets::page_width,
};
use gpui::{AnyElement, Context, Div, Stateful, Window, div, prelude::*, px, rgb};
use orin_settings::{Page, SettingsSection};

const MAX_CONTENT_WIDTH: f32 = 760.0;

impl Render for SettingsPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let Some(Page::Settings(section)) = self.settings(cx).page else {
            return div().into_any_element();
        };
        self.keep_keyboard(window, cx);
        self.listen_for_wrappers(window, cx);
        self.launch.name_fields(cx);
        self.keyboard.name_search(cx);
        let content_width = content_column_width(window);
        tab_moves_focus(div())
            .flex()
            .flex_1()
            .min_h_0()
            .w_full()
            .key_context("Settings")
            .track_focus(&self.focus)
            .on_action(cx.listener(|view, _: &CloseSettings, window, cx| view.escape(window, cx)))
            .child(self.settings_navigation(section, cx))
            .child(self.settings_content(section, content_width, cx))
            .into_any_element()
    }
}

/// GPUI wraps text only inside a width known in pixels, so the content width is computed: what
/// the navigation leaves, up to a readable line length.
fn content_column_width(window: &Window) -> f32 {
    (page_width(window) - theme::metric(navigation::WIDTH))
        .min(theme::metric(MAX_CONTENT_WIDTH))
        .max(0.)
}

impl SettingsPage {
    /// The open section, scrolling, in a column `width` logical pixels wide.
    fn settings_content(
        &self,
        section: SettingsSection,
        width: f32,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let area = div()
            .id("settings-content")
            .flex_1()
            .min_w_0()
            .h_full()
            .overflow_y_scroll()
            .bg(rgb(theme::colors().background));
        reveals_focus(area, &self.scroll).child(self.section_column(section, width, cx))
    }

    /// The section's heading and settings, in a column `width` logical pixels wide.
    fn section_column(&self, section: SettingsSection, width: f32, cx: &Context<Self>) -> Div {
        theme::column()
            .w(px(width))
            .px_6()
            .py_4()
            .gap_5()
            .child(self.settings_heading(section, cx))
            .children(self.section_settings(section, cx))
    }

    /// The section's title, and the button that closes the page.
    fn settings_heading(&self, section: SettingsSection, cx: &Context<Self>) -> Div {
        theme::row()
            .gap_2()
            .child(
                div()
                    .flex_1()
                    .text_size(theme::scaled(theme::HEADING_TEXT))
                    .text_color(rgb(theme::colors().text))
                    .child(section.title()),
            )
            .child(
                ControlSpec::new("settings-close", &self.controls, cx)
                    .tooltip(texts::close())
                    .icon(Icon::Close, |view, window, cx| view.close(window, cx)),
            )
    }

    fn section_settings(&self, section: SettingsSection, cx: &Context<Self>) -> Vec<AnyElement> {
        match section {
            SettingsSection::Appearance => self.appearance_settings(cx),
            SettingsSection::Accounts => vec![
                self.orin_account.clone().into_any_element(),
                self.accounts.clone().into_any_element(),
            ],
            SettingsSection::Agents => self.agents_settings(cx),
            SettingsSection::Layout => self.layout_settings(cx),
            SettingsSection::Keyboard => self.keyboard_settings(cx),
            SettingsSection::About => self.about_settings(cx),
            SettingsSection::Updates => vec![self.updates.clone().into_any_element()],
        }
    }
}
