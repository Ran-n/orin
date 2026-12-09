// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/15 21:40:54.603429
//+ Revised: 	2026/11/29 18:09:38.463773
// -----------------------------------------------------------------------------

//! Settings › Appearance: the themes and the text size, around the font pickers.

use super::{FontSlot, setting};
use crate::shared::SharedAccess;
use crate::{
    assets::Icon,
    controls::{ControlSpec, Emphasis},
    keymap,
    settings_page::SettingsPage,
    theme,
};
use gpui::{AnyElement, App, Context, div, prelude::*, rgb};
use orin_settings::{Appearance, Theme};

impl SettingsPage {
    /// Use `theme`. Not once Orin quits: the final save has its copy of the settings, so a theme
    /// chosen then would show and be lost.
    pub fn choose_theme(&mut self, theme: Theme, cx: &mut Context<Self>) {
        if self.closing(cx) {
            return;
        }
        if self.settings(cx).appearance.theme != theme {
            self.shared.as_mut(cx).settings.appearance.theme = theme;
            self.changed(cx);
        }
    }

    pub(super) fn appearance_settings(&self, cx: &Context<Self>) -> Vec<AnyElement> {
        vec![
            self.theme_setting(cx),
            setting(
                "Interface font",
                "Used for menus, buttons, conversations, and the Markdown preview.",
                self.font_picker_control(FontSlot::Interface, cx),
            ),
            setting(
                "Code font",
                "Used for the editor, the terminal, diffs, and code blocks.",
                self.font_picker_control(FontSlot::Code, cx),
            ),
            setting("Text size", text_size_keys(cx), self.text_size_control(cx)),
        ]
    }

    /// The theme cards, in a row that wraps when the window is narrow.
    fn theme_setting(&self, cx: &Context<Self>) -> AnyElement {
        setting(
            "Theme",
            "Colours for the whole window. Gruvbox Dark Hard is the default.",
            div()
                .flex()
                .flex_wrap()
                .gap_3()
                .children(Theme::ALL.map(|choice| self.theme_card(choice, cx)))
                .into_any_element(),
        )
    }

    fn text_size_control(&self, cx: &Context<Self>) -> AnyElement {
        let size = self.settings(cx).appearance.text_size;
        theme::row()
            .gap_1()
            .child(self.smaller_text_button(size, cx))
            .child(
                div()
                    .min_w(theme::scaled(56.))
                    .flex()
                    .justify_center()
                    .text_color(rgb(theme::colors().text))
                    .child(format!("{size:.0} px")),
            )
            .child(self.larger_text_button(size, cx))
            .child(div().w(theme::scaled(8.)))
            .child(self.default_text_size_button(size, cx))
            .into_any_element()
    }

    fn smaller_text_button(&self, size: f32, cx: &Context<Self>) -> AnyElement {
        ControlSpec::new("text-smaller", &self.controls, cx)
            .enabled(!self.closing(cx) && size > Appearance::MIN_TEXT_SIZE)
            .emphasis(Emphasis::Normal)
            .tooltip(keymap::with_keys("Smaller text", "smaller_text", cx))
            .icon_text(Icon::SmallerText, "Smaller", |view, _, cx| {
                view.step_text_size(-1., cx)
            })
    }

    fn larger_text_button(&self, size: f32, cx: &Context<Self>) -> AnyElement {
        ControlSpec::new("text-larger", &self.controls, cx)
            .enabled(!self.closing(cx) && size < Appearance::MAX_TEXT_SIZE)
            .tooltip(keymap::with_keys("Larger text", "larger_text", cx))
            .icon_text(Icon::LargerText, "Larger", |view, _, cx| {
                view.step_text_size(1., cx)
            })
    }

    fn default_text_size_button(&self, size: f32, cx: &Context<Self>) -> AnyElement {
        ControlSpec::new("text-default", &self.controls, cx)
            .enabled(!self.closing(cx) && size != Appearance::DEFAULT_TEXT_SIZE)
            .tooltip(keymap::with_keys(
                "Default text size",
                "default_text_size",
                cx,
            ))
            .text(
                format!("Default ({:.0} px)", Appearance::DEFAULT_TEXT_SIZE),
                |view, _, cx| view.default_text_size(cx),
            )
    }
}

/// What the text size setting says about its keys, from the keys bound now.
fn text_size_keys(cx: &App) -> String {
    let key = |action| keymap::shortcut_text(action, cx).unwrap_or_else(|| "No key".into());
    format!(
        "Everything grows with it. {} and {} change it anywhere; {} resets it.",
        key("smaller_text"),
        key("larger_text"),
        key("default_text_size"),
    )
}
