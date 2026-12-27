/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/16 12:25:46.575673
+ Revised: 	2026/12/27 04:09:36.869402
*/

//! The Get started section: a few first steps, each opening the settings it is about.

use crate::shared::SharedAccess;
use crate::{
    assets::Icon,
    controls::{icon, measured},
    layout::press_card,
    texts::welcome as texts,
    theme,
    workspace::Workspace,
};
use gpui::{AnyElement, Context, Div, FontWeight, Stateful, div, prelude::*, px, rgb};
use orin_settings::SettingsSection;

const CARD_RADIUS: f32 = 6.0;
/// The card's icon sits a little lower to line up with the first line of its title.
const ICON_OFFSET: f32 = 2.0;
/// The width a card's icon, gap and padding take from its text.
const CARD_CHROME: f32 = 56.0;

/// One first step: where it leads and what it says.
struct Step {
    id: &'static str,
    glyph: Icon,
    title: fn() -> &'static str,
    description: fn() -> &'static str,
    target: SettingsSection,
}

const STEPS: [Step; 3] = [
    Step {
        id: "welcome-step-theme",
        glyph: Icon::Preview,
        title: texts::theme,
        description: texts::theme_about,
        target: SettingsSection::Appearance,
    },
    Step {
        id: "welcome-step-agents",
        glyph: Icon::Account,
        title: texts::agents,
        description: texts::agents_about,
        target: SettingsSection::Accounts,
    },
    Step {
        id: "welcome-step-layout",
        glyph: Icon::ResetLayout,
        title: texts::layout,
        description: texts::layout_about,
        target: SettingsSection::Layout,
    },
];

impl Workspace {
    pub(super) fn get_started(&self, width: f32, cx: &Context<Self>) -> Vec<AnyElement> {
        STEPS
            .iter()
            .map(|step| self.step_card(step, width, cx))
            .collect()
    }

    fn step_card(&self, step: &Step, width: f32, cx: &Context<Self>) -> AnyElement {
        let target = step.target;
        let card = card_frame(step.id, width)
            .child(
                div()
                    .pt(px(ICON_OFFSET))
                    .child(icon(step.glyph, theme::colors().accent)),
            )
            .child(step_text(step, width))
            .child(measured(step.id, !self.closing(cx), &self.controls));
        press_card(card, cx, move |view, window, cx| {
            view.open_settings(target, window, cx)
        })
        .into_any_element()
    }
}

/// A step's card as drawn, before it is made to respond to the pointer.
fn card_frame(id: &'static str, width: f32) -> Stateful<Div> {
    let colors = theme::colors();
    div()
        .id(id)
        .relative()
        .w(px(width))
        .flex()
        .gap_3()
        .p_3()
        .mb_2()
        .rounded(theme::scaled(CARD_RADIUS))
        .bg(rgb(colors.panel))
        .border_1()
        .border_color(rgb(colors.border))
        .hover(|style| style.bg(rgb(theme::colors().hover)))
}

/// The step's title over its description, wrapped inside the card's `width`.
fn step_text(step: &Step, width: f32) -> Div {
    let colors = theme::colors();
    let title = div()
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(rgb(colors.text))
        .child((step.title)());
    let description = div()
        .w_full()
        .whitespace_normal()
        .text_size(theme::scaled(theme::SMALL_TEXT))
        .text_color(rgb(colors.muted))
        .child((step.description)());
    theme::column()
        .w(px((width - theme::metric(CARD_CHROME)).max(0.)))
        .gap_1()
        .child(title)
        .child(description)
}
