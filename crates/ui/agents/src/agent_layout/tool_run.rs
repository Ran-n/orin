// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 00:13:04.838555
//+ Revised: 	2026/11/24 07:48:36.342476
// -----------------------------------------------------------------------------

//! A run of tool calls folded to one quiet line, "● Read 3 files, ran 2 commands"; a click lists
//! the calls one line each, and a click on a call shows its IN and OUT. A run of one call is that
//! call's line. A run holding a call that waits on permission is drawn open.

use super::{press::fold_line, timeline::timeline_row, tool_block::status_color};
use crate::{
    agent_details::tool_label,
    agent_view::AgentView,
    controls::{Availability, hint, measured},
    theme,
};
use gpui::{AnyElement, Context, Div, FontWeight, SharedString, div, prelude::*, rgb};
use orin_agents::{RunState, RunSummary, ToolCall, run_summary};

/// How far a run's calls are indented under its line.
const CALL_INDENT: f32 = 12.0;

impl AgentView {
    /// The run of `calls` made after message `after_message`.
    pub(super) fn tool_run(
        &self,
        after_message: usize,
        calls: &[&ToolCall],
        cx: &Context<Self>,
    ) -> AnyElement {
        if let [call] = calls {
            return timeline_row(Some(status_color(&call.status)), self.call(call, cx))
                .into_any_element();
        }
        let id = format!("run-{after_message}");
        let waiting = calls.iter().any(|call| self.waits_on_permission(call));
        let open = waiting || self.open.contains(&id);
        let summary = run_summary(calls);
        let dot = run_dot(summary.state);
        let listed = open.then(|| self.run_calls(calls, cx));
        let line = self.run_line(id, summary, cx);
        timeline_block(dot, line, listed)
    }

    /// The run's one line: its counts, the live call's title, and how many failed. A click opens
    /// or shuts the list of calls.
    fn run_line(&self, id: String, summary: RunSummary, cx: &Context<Self>) -> impl IntoElement {
        let key = format!("tool-{id}");
        let line = theme::row()
            .id(SharedString::from(key.clone()))
            .relative()
            .child(measured(key, Availability::Enabled, &self.controls))
            .flex_wrap()
            .text_color(rgb(theme::colors().muted))
            .child(summary.text)
            .children(summary.live.map(|live| format!(" · {live}")))
            .children(failure_note(summary.failed));
        fold_line(line, id, cx)
    }

    /// The calls of an open run, each indented under the run's line.
    fn run_calls(&self, calls: &[&ToolCall], cx: &Context<Self>) -> Div {
        theme::column()
            .pl(theme::scaled(CALL_INDENT))
            .pt_1()
            .gap_1()
            .children(calls.iter().map(|call| self.indented_call(call, cx)))
    }

    fn waits_on_permission(&self, call: &ToolCall) -> bool {
        self.snapshot
            .pending_permissions
            .iter()
            .any(|request| request.tool_call_id == call.id)
    }

    /// A call inside an open run: its own dot, then its line and details.
    fn indented_call(&self, call: &ToolCall, cx: &Context<Self>) -> Div {
        let dot = div()
            .flex_shrink_0()
            .mt(theme::scaled(5.))
            .size(theme::scaled(7.))
            .rounded_full()
            .bg(rgb(status_color(&call.status)));
        theme::row()
            .items_start()
            .gap_2()
            .child(dot)
            .child(self.call(call, cx))
    }

    /// One call: the kind in bold, then its title; a click shows or hides its IN and OUT.
    fn call(&self, call: &ToolCall, cx: &Context<Self>) -> Div {
        let id = format!("call-{}", call.id);
        let open = self.waits_on_permission(call) || self.open.contains(&id);
        let line = self.call_line(call, id, cx);
        theme::column()
            .flex_1()
            .min_w_0()
            .text_size(theme::scaled(theme::SMALL_TEXT))
            .child(line)
            .children(open.then(|| self.call_details(call, cx)))
    }

    /// The call's clickable line, its tooltip the status in words.
    fn call_line(&self, call: &ToolCall, id: String, cx: &Context<Self>) -> impl IntoElement {
        let line = div()
            .id(SharedString::from(format!("tool-{}", call.id)))
            .relative()
            .child(measured(
                format!("tool-{}", call.id),
                Availability::Enabled,
                &self.controls,
            ))
            .whitespace_normal()
            .tooltip(hint(tool_label(&call.status)))
            .child(call_heading(call));
        fold_line(line, id, cx)
    }
}

/// The bold kind, then the title, which is red for a failed call.
fn call_heading(call: &ToolCall) -> Div {
    let colors = theme::colors();
    let title_color = if call.status == "failed" {
        colors.error
    } else {
        colors.muted
    };
    div()
        .flex()
        .flex_wrap()
        .gap_1()
        .child(
            div()
                .font_weight(FontWeight::BOLD)
                .text_color(rgb(colors.text))
                .child(call_kind(call)),
        )
        .child(div().text_color(rgb(title_color)).child(call.title.clone()))
}

/// " · 2 failed" after a run's counts, when any of its calls failed.
fn failure_note(failed: usize) -> Option<Div> {
    (failed > 0).then(|| {
        div()
            .text_color(rgb(theme::colors().error))
            .child(format!(" · {failed} failed"))
    })
}

/// A timeline row holding a run's line and, when open, its calls.
fn timeline_block(dot: u32, line: impl IntoElement, listed: Option<Div>) -> AnyElement {
    timeline_row(
        Some(dot),
        theme::column()
            .text_size(theme::scaled(theme::SMALL_TEXT))
            .child(line)
            .children(listed),
    )
    .into_any_element()
}

/// The dot for a run: running is warning, failed is error, left unfinished is faint, done is the
/// added colour.
pub fn run_dot(state: RunState) -> u32 {
    let colors = theme::colors();
    match state {
        RunState::Running => colors.warning,
        RunState::Failed => colors.error,
        RunState::Stopped => colors.faint,
        RunState::Done => colors.git.added,
    }
}

/// The word shown in bold: the call's kind, or the first word of its title when it has none.
pub fn call_kind(call: &ToolCall) -> String {
    let word = if call.kind.is_empty() {
        call.title.split_whitespace().next().unwrap_or("Tool")
    } else {
        &call.kind
    };
    let mut chars = word.chars();
    chars.next().map_or_else(String::new, |first| {
        first.to_uppercase().chain(chars).collect()
    })
}
