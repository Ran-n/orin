// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 12:25:46.575673
//+ Revised: 	2026/11/24 07:51:47.964692
// -----------------------------------------------------------------------------

//! The Get started section: a few first steps, each opening the settings it is about.

use crate::shared::SharedAccess;
use crate::{
    assets::Icon,
    controls::{icon, measured},
    layout::press_card,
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
    title: &'static str,
    description: &'static str,
    target: SettingsSection,
}

const STEPS: [Step; 3] = [
    Step {
        id: "welcome-step-theme",
        glyph: Icon::Preview,
        title: "Make it yours",
        description: "Pick a theme, the interface and code fonts, and the text size.",
        target: SettingsSection::Appearance,
    },
    Step {
        id: "welcome-step-agents",
        glyph: Icon::Account,
        title: "Connect your agents",
        description: "Sign in to Claude Code and Codex with their own tools; Orin starts them for you.",
        target: SettingsSection::Accounts,
    },
    Step {
        id: "welcome-step-layout",
        glyph: Icon::ResetLayout,
        title: "Arrange the window",
        description: "Drag headers to move the agents, conversation, and review; drag dividers to resize.",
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
        .child(step.title);
    let description = div()
        .w_full()
        .whitespace_normal()
        .text_size(theme::scaled(theme::SMALL_TEXT))
        .text_color(rgb(colors.muted))
        .child(step.description);
    theme::column()
        .w(px((width - theme::metric(CARD_CHROME)).max(0.)))
        .gap_1()
        .child(title)
        .child(description)
}
