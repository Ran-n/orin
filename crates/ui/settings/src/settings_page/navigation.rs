// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/15 21:40:55.760091
//+ Revised: 	2026/11/30 05:42:02.376712
// -----------------------------------------------------------------------------

//! The list of sections down the left side of the Settings page.

use crate::shared::SharedAccess;
use crate::{
    assets::Icon,
    controls::{ControlSpec, Emphasis},
    settings_page::SettingsPage,
    theme,
};
use gpui::{AnyElement, Context, Div, div, prelude::*, rgb};
use orin_settings::SettingsSection;

pub(super) const WIDTH: f32 = 190.0;

impl SettingsPage {
    /// The list of sections down the left side, with `section` marked as the open one.
    pub(super) fn settings_navigation(&self, section: SettingsSection, cx: &Context<Self>) -> Div {
        let colors = theme::colors();
        theme::column()
            .w(theme::scaled(WIDTH))
            .flex_shrink_0()
            .h_full()
            .p_2()
            .gap_1()
            .bg(rgb(colors.panel))
            .border_r_1()
            .border_color(rgb(colors.border))
            .child(navigation_heading())
            .children(SettingsSection::ALL.map(|entry| self.section_button(entry, section, cx)))
    }

    /// The button that opens `entry`, marked when it is the `open` section.
    fn section_button(
        &self,
        entry: SettingsSection,
        open: SettingsSection,
        cx: &Context<Self>,
    ) -> AnyElement {
        ControlSpec::new(
            format!("settings-section-{}", entry.key()),
            &self.controls,
            cx,
        )
        .enabled(!self.closing(cx))
        .full_width()
        .emphasis(if entry == open {
            Emphasis::Selected
        } else {
            Emphasis::Ghost
        })
        .icon_text(
            section_icon(entry),
            entry.title(),
            move |view, window, cx| view.open(entry, window, cx),
        )
    }
}

/// The word "Settings" above the section list.
fn navigation_heading() -> Div {
    div()
        .px_2()
        .py_1()
        .text_size(theme::scaled(theme::SMALL_TEXT))
        .text_color(rgb(theme::colors().muted))
        .child("Settings")
}

fn section_icon(section: SettingsSection) -> Icon {
    match section {
        SettingsSection::Appearance => Icon::Preview,
        SettingsSection::Accounts => Icon::Account,
        SettingsSection::Agents => Icon::Agents,
        SettingsSection::Layout => Icon::ResetLayout,
        SettingsSection::Keyboard => Icon::Keyboard,
        SettingsSection::About => Icon::Info,
        SettingsSection::Updates => Icon::Refresh,
    }
}
