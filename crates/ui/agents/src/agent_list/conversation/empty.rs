/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/16 12:25:39.634998
+ Revised: 	2026/12/02 16:35:27.542577
*/

//! The conversation before any session runs: the mascot and one button per agent.

use super::ConversationPane;
use crate::{
    agent_list::{AgentListEvent, ORIN},
    assets::{self, Icon},
    controls::{ControlSpec, reveals_focus},
    shared::SharedAccess,
    theme,
};
use gpui::{AnyElement, Context, Div, div, img, prelude::*, px, rgb};
use orin_settings::SettingsSection;

const MASCOT_SIZE: f32 = 72.0;
/// The width of the launch buttons in the empty conversation.
const LAUNCHER_WIDTH: f32 = 190.0;
const SETUP_NOTE_WIDTH: f32 = 360.0;
const HEADING: &str = "What will you create?";
const START_AN_AGENT: &str = "Start Orin and give it an intention.";
const OPEN_A_PROJECT: &str = "Open a project, then start Orin to carry it forward.";
const SETUP_NOTE: &str =
    "Orin runs on Claude Code, Codex or Gemini CLI: install one of them and Node.js, then sign in.";
const START_ORIN: &str = "start-orin";

impl ConversationPane {
    /// Nothing running yet: the mascot, then one prominent button that starts Orin. When no
    /// engine can run it, the button is greyed out, with an explanation; while some engine is
    /// missing, the way to set it up.
    pub(super) fn empty_agents(&self, scale_factor: f32, cx: &Context<Self>) -> AnyElement {
        let missing = self.some_agent_missing(cx);
        let none = self.list.read(cx).orin_engine(cx).is_none();
        let page = theme::column()
            .id("agent-welcome")
            .flex_1()
            .overflow_y_scroll()
            .items_center()
            .justify_center()
            .p_4()
            .gap_2();
        reveals_focus(page, &self.launchers_scroll)
            .child(mascot(scale_factor))
            .child(heading())
            .child(self.invitation(cx))
            .child(self.launcher(cx))
            .children(none.then(setup_note))
            .children(missing.then(|| self.setup_button(cx)))
            .into_any_element()
    }

    /// Whether any agent's tool is missing, so it is greyed out and the setup note is due.
    fn some_agent_missing(&self, cx: &Context<Self>) -> bool {
        self.list
            .read(cx)
            .providers
            .iter()
            .any(|(_, status)| !status.available)
    }

    fn invitation(&self, cx: &Context<Self>) -> Div {
        let text = if self.list.read(cx).folder.is_some() {
            START_AN_AGENT
        } else {
            OPEN_A_PROJECT
        };
        div()
            .text_size(theme::scaled(theme::SMALL_TEXT))
            .text_color(rgb(theme::colors().muted))
            .text_center()
            .child(text)
    }

    /// Its tooltip says what it starts, or why it can't.
    fn launcher(&self, cx: &Context<Self>) -> AnyElement {
        let block = self.list.read(cx).orin_block(cx);
        let button = ControlSpec::new(START_ORIN, &self.controls, cx)
            .enabled(block.is_none())
            .large()
            .full_width()
            .tooltip(block.unwrap_or_else(|| "Start an Orin session".to_owned()))
            .icon_text(Icon::Agents, ORIN, |view, _, cx| {
                view.list.update(cx, |list, cx| list.launch_orin(cx))
            });
        div()
            .w(theme::scaled(LAUNCHER_WIDTH))
            .flex_shrink_0()
            .pt_2()
            .child(button)
            .into_any_element()
    }

    fn setup_button(&self, cx: &Context<Self>) -> AnyElement {
        ControlSpec::new("setup-agents", &self.controls, cx)
            .enabled(!self.closing(cx))
            .tooltip("Open Settings › Accounts")
            .icon_text(Icon::Settings, "Set up agents", |view, _, cx| {
                view.list.update(cx, |_, cx| {
                    cx.emit(AgentListEvent::OpenSettings(SettingsSection::Accounts))
                })
            })
    }
}

/// The mascot at the pixel size of the window's scale factor.
fn mascot(scale_factor: f32) -> impl IntoElement {
    img(assets::mascot((MASCOT_SIZE * scale_factor).round() as u32)).size(px(MASCOT_SIZE))
}

fn heading() -> Div {
    div()
        .text_size(theme::scaled(theme::HEADING_TEXT))
        .child(HEADING)
}

/// Says once, under the buttons, what the greyed-out agents are missing.
fn setup_note() -> Div {
    div()
        .max_w(theme::scaled(SETUP_NOTE_WIDTH))
        .pt_2()
        .text_size(theme::scaled(theme::SMALL_TEXT))
        .text_color(rgb(theme::colors().muted))
        .whitespace_normal()
        .text_center()
        .child(SETUP_NOTE)
}
