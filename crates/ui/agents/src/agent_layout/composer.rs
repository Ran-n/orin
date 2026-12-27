/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/16 12:25:38.887471
+ Revised: 	2026/12/27 04:03:54.892730
*/

//! The message box: the draft, what the agent is doing, and the one action that fits it.

use crate::{
    agent_view::{AgentView, status_color, status_label},
    assets::Icon,
    controls::{ControlSpec, Emphasis},
    texts::{conversation, message_box as texts},
    theme,
};
use gpui::{AnyElement, Context, Div, div, prelude::*, rgb};
use orin_agents::{AgentStatus, ConfigOption};
use orin_settings::SendKey;

/// The message box grows with its text between these heights, then scrolls.
const COMPOSER_MIN_HEIGHT: f32 = 52.0;
const COMPOSER_MAX_LINES: f32 = 10.0;
const COMPOSER_RADIUS: f32 = 8.0;
const STATUS_DOT_SIZE: f32 = 7.0;

/// Whether Send queues the message instead of sending it.
#[derive(Clone, Copy)]
enum Queues {
    Yes,
    No,
}

/// The hint shown while the agent is ready for a message and no picker takes the row.
fn send_hint(key: SendKey) -> Div {
    div()
        .flex_1()
        .min_w_0()
        .overflow_hidden()
        .whitespace_nowrap()
        .text_size(theme::scaled(theme::TINY_TEXT))
        .text_color(rgb(theme::colors().muted))
        .child(crate::agent_view::send_keys::send_hint(key))
}

/// What the agent is doing, in `words`, with a dot in the colour of `status`.
fn status_line(status: AgentStatus, words: String) -> Div {
    let dot = div()
        .size(theme::scaled(STATUS_DOT_SIZE))
        .flex_shrink_0()
        .rounded_full()
        .bg(rgb(status_color(status)));
    theme::row()
        .flex_1()
        // Its words give way first, to "…" and then to nothing, but never its dot.
        .min_w(theme::scaled(STATUS_DOT_SIZE))
        .gap_2()
        .overflow_hidden()
        .whitespace_nowrap()
        .text_size(theme::scaled(theme::SMALL_TEXT))
        .text_color(rgb(theme::colors().soft_text))
        .child(dot)
        .child(theme::ellipsized(words))
}

impl AgentView {
    /// The message box: the draft, then what the agent is doing beside the one action that fits
    /// it. Send while the agent can take an instruction, Stop while it is working.
    pub(super) fn composer_box(&self, cx: &Context<Self>) -> AnyElement {
        let colors = theme::colors();
        let area = theme::column()
            .flex_shrink_0()
            .m_3()
            .mt_0()
            .rounded(theme::scaled(COMPOSER_RADIUS))
            .border_1()
            .border_color(rgb(colors.border))
            .bg(rgb(colors.panel))
            .overflow_hidden()
            .children(self.draft_images(cx))
            .child(self.draft_area(cx))
            .child(self.composer_footer(cx))
            // Before the box sees them: the open menu's keys move, pick and close it.
            .capture_key_down(cx.listener(Self::menu_key));
        self.takes_drops(area, cx).into_any_element()
    }

    /// The draft, at the height its drawn rows need.
    fn draft_area(&self, cx: &Context<Self>) -> Div {
        div()
            .h(theme::scaled(self.composer_height(cx)))
            .child(self.composer.clone())
    }

    /// The chips, the status, the context meter and the one action, in a row under the draft.
    fn composer_footer(&self, cx: &Context<Self>) -> Div {
        theme::row()
            .px_2()
            .pb_2()
            .gap_2()
            .children(self.commands_button(cx))
            .children(self.paperclip(cx))
            .children(self.chips.clone().filter(|_| self.has_pickers()))
            .child(self.composer_status())
            .children(self.context_meter(cx))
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
        if let Some(target) = self.switching_to() {
            return status_line(
                AgentStatus::Working,
                conversation::switching(target.label()),
            );
        }
        let status = self.snapshot.status;
        if status == AgentStatus::Ready && self.has_pickers() {
            return div();
        }
        if status == AgentStatus::Ready {
            return send_hint(self.chat.send_key);
        }
        status_line(status, status_label(status).to_owned())
    }

    /// Send while the agent can take a message; Stop, then Send (which then queues), while it works.
    fn composer_action(&self, cx: &Context<Self>) -> AnyElement {
        if !self.snapshot.is_busy() {
            return self.send_control(cx);
        }
        // Send keeps its place at the right end, so a double click on Send queues (or does
        // nothing) instead of landing on Stop.
        theme::row()
            .flex_shrink_0()
            .gap_1()
            .child(self.stop_control(cx))
            .child(self.send_control(cx))
            .into_any_element()
    }

    fn send_control(&self, cx: &Context<Self>) -> AnyElement {
        let queues = self.must_wait();
        ControlSpec::new("agent-send", &self.controls, cx)
            .enabled(self.can_send(cx))
            .emphasis(Emphasis::Primary)
            .tooltip(self.send_tooltip(queues))
            .icon(Icon::Send, |view, _, cx| view.send_prompt(cx))
    }

    /// Something written can go out or be queued, or a stopped queue can go on.
    fn can_send(&self, cx: &Context<Self>) -> bool {
        let written = !self.draft(cx).is_blank();
        let takes = self.snapshot.status == AgentStatus::Ready || self.waits_for_agent();
        let resumes = !written && self.queue.is_paused() && !self.queue.is_empty();
        let room = !self.waits() || !self.queue.is_full();
        (written && takes && room) || resumes
    }

    /// What Send does: send now, queue, or nothing because the queue is full.
    fn send_tooltip(&self, queues: Queues) -> String {
        let key = crate::agent_view::send_keys::send_key_label(self.chat.send_key);
        match queues {
            Queues::No => texts::send(key),
            Queues::Yes if self.queue.is_full() => texts::queue_full().to_owned(),
            Queues::Yes => texts::queue(key),
        }
    }

    fn must_wait(&self) -> Queues {
        if self.waits() {
            Queues::Yes
        } else {
            Queues::No
        }
    }

    fn waits(&self) -> bool {
        self.waits_for_agent() || !self.queue.is_empty()
    }

    /// Stop, or that it is already stopping: a second press could only be refused.
    fn stop_control(&self, cx: &Context<Self>) -> AnyElement {
        let stopping = self.snapshot.status == AgentStatus::Cancelling;
        let (label, hint) = if stopping {
            (texts::stopping(), texts::about_stopping())
        } else {
            (texts::stop(), texts::about_stop())
        };
        ControlSpec::new("agent-cancel", &self.controls, cx)
            .enabled(!stopping)
            // A press held through the turn starting must not stop what it sent.
            .single_press()
            .emphasis(Emphasis::Danger)
            .tooltip(hint)
            .icon_text(Icon::Stop, label, |view, _, cx| view.cancel(cx))
    }
}
