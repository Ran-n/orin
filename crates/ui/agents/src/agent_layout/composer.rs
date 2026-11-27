// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 12:25:38.887471
//+ Revised: 	2026/11/25 19:51:03.221821
// -----------------------------------------------------------------------------

//! The message box: the draft, what the agent is doing, and the one action that fits it.

use crate::{
    agent_view::{AgentView, status_color, status_label},
    assets::Icon,
    controls::{ControlSpec, Emphasis},
    theme,
};
use gpui::{AnyElement, Context, Div, div, prelude::*, rgb};
use orin_agents::{AgentStatus, ConfigOption};

/// The message box grows with its text between these heights, then scrolls.
const COMPOSER_MIN_HEIGHT: f32 = 52.0;
const COMPOSER_MAX_LINES: f32 = 10.0;
const COMPOSER_RADIUS: f32 = 8.0;
const STATUS_DOT_SIZE: f32 = 7.0;
const SEND_HINT: &str = "Enter to send · Shift+Enter for a new line";

/// The hint shown while the agent is ready for a message and no picker takes the row.
fn send_hint() -> Div {
    div()
        .flex_1()
        .min_w_0()
        .overflow_hidden()
        .whitespace_nowrap()
        .text_size(theme::scaled(theme::TINY_TEXT))
        .text_color(rgb(theme::colors().muted))
        .child(SEND_HINT)
}

/// What the agent is doing, with a dot in its status colour.
fn working_status(status: AgentStatus) -> Div {
    let dot = div()
        .size(theme::scaled(STATUS_DOT_SIZE))
        .flex_shrink_0()
        .rounded_full()
        .bg(rgb(status_color(status)));
    theme::row()
        .flex_1()
        .gap_2()
        .overflow_hidden()
        .whitespace_nowrap()
        .text_size(theme::scaled(theme::SMALL_TEXT))
        .text_color(rgb(theme::colors().soft_text))
        .child(dot)
        .child(status_label(status))
}

impl AgentView {
    /// The message box: the draft, then what the agent is doing beside the one action that fits
    /// it. Send while the agent can take an instruction, Stop while it is working.
    pub(super) fn composer_box(&self, cx: &Context<Self>) -> AnyElement {
        let colors = theme::colors();
        theme::column()
            .flex_shrink_0()
            .m_3()
            .mt_0()
            .rounded(theme::scaled(COMPOSER_RADIUS))
            .border_1()
            .border_color(rgb(colors.border))
            .bg(rgb(colors.panel))
            .overflow_hidden()
            .child(self.draft_area(cx))
            .child(self.composer_footer(cx))
            .into_any_element()
    }

    /// The draft, at the height its drawn rows need.
    fn draft_area(&self, cx: &Context<Self>) -> Div {
        div()
            .h(theme::scaled(self.composer_height(cx)))
            .child(self.composer.clone())
    }

    /// The chips, the status, and the one action, in a row under the draft.
    fn composer_footer(&self, cx: &Context<Self>) -> Div {
        theme::row()
            .px_2()
            .pb_2()
            .gap_2()
            .children(self.chips.clone().filter(|_| self.has_pickers()))
            .child(self.composer_status())
            .child(self.composer_action(cx))
    }

    /// Drawn rows, so a long line that wraps grows the box like a typed line break does.
    fn composer_height(&self, cx: &Context<Self>) -> f32 {
        let rows = self.composer.read(cx).visual_rows.max(1) as f32;
        let lines = rows.min(COMPOSER_MAX_LINES);
        (lines * theme::CODE_LINE + 2. * theme::CODE_PADDING).max(COMPOSER_MIN_HEIGHT)
    }

    /// Whether the agent offers options to pick, which then take the row.
    fn has_pickers(&self) -> bool {
        let options = &self.snapshot.config_options;
        self.chips.is_some() && options.iter().any(ConfigOption::shown)
    }

    /// How to send while the agent is ready (when no pickers take the row); otherwise what it
    /// is doing.
    fn composer_status(&self) -> Div {
        let status = self.snapshot.status;
        if status == AgentStatus::Ready && self.has_pickers() {
            return div();
        }
        if status == AgentStatus::Ready {
            return send_hint();
        }
        working_status(status)
    }

    fn composer_action(&self, cx: &Context<Self>) -> AnyElement {
        if self.snapshot.is_busy() {
            return self.stop_control(cx);
        }
        let draft = self.composer.read(cx).buffer().text();
        let can_send = self.snapshot.status == AgentStatus::Ready && !draft.trim().is_empty();
        ControlSpec::new("agent-send", &self.controls, cx)
            .enabled(can_send)
            .emphasis(Emphasis::Primary)
            .tooltip("Send (Enter)")
            .icon(Icon::Send, |view, _, cx| view.send_prompt(cx))
    }

    /// Stop, or that it is already stopping: a second press could only be refused.
    fn stop_control(&self, cx: &Context<Self>) -> AnyElement {
        let stopping = self.snapshot.status == AgentStatus::Cancelling;
        let (label, hint) = if stopping {
            ("Stopping…", "The agent is ending this turn")
        } else {
            ("Stop", "Stop this turn")
        };
        ControlSpec::new("agent-cancel", &self.controls, cx)
            .enabled(!stopping)
            // Stop takes Send's place: a double click on Send must not stop what it sent.
            .single_press()
            .emphasis(Emphasis::Danger)
            .tooltip(hint)
            .icon_text(Icon::Stop, label, |view, _, cx| view.cancel(cx))
    }
}
