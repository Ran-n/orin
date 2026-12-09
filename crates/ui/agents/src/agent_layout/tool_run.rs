// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 00:13:04.838555
//+ Revised: 	2026/11/29 03:04:34.954146
// -----------------------------------------------------------------------------

//! A tool call on the timeline, as the Claude Code extension for VS Code draws it: its dot, the
//! tool in bold and what it worked on in the code font. A command or a change shows its IN and
//! OUT (or its diff) under the line straight away, a read only when clicked; a click on the line
//! folds or opens it either way. Two or more reads that finished in a row are one line,
//! "Read a.rs, b.rs", and a click lists them. A call waiting on permission is always open.

use super::{
    press::fold_line,
    timeline::timeline_row,
    tool_block::status_color,
    tool_words::{call_kind, opens_by_default, title_after_kind},
};
use crate::{
    agent_details::{shown_path, tool_label},
    agent_view::AgentView,
    controls::{Availability, hint, measured},
    theme,
};
use gpui::{AnyElement, Context, Div, FontWeight, SharedString, div, prelude::*, rgb};
use orin_agents::ToolCall;

/// How far a run's reads are indented under its line.
const CALL_INDENT: f32 = 12.0;
impl AgentView {
    /// The row for `calls`: one call, or a run of finished reads.
    pub(super) fn tool_run(&self, calls: &[&ToolCall], cx: &Context<Self>) -> AnyElement {
        if let [call] = calls {
            return timeline_row(Some(status_color(&call.status)), self.call(call, cx))
                .into_any_element();
        }
        let id = format!(
            "reads-{}",
            calls.first().map_or("", |call| call.id.as_str())
        );
        let waiting = calls.iter().any(|call| self.waits_on_permission(call));
        let open = waiting || self.open.contains(&id);
        let listed = open.then(|| self.run_calls(calls, cx));
        let line = self.reads_line(id, calls, cx);
        timeline_row(
            Some(theme::colors().git.added),
            theme::column()
                .text_size(theme::scaled(theme::SMALL_TEXT))
                .child(line)
                .children(listed),
        )
        .into_any_element()
    }

    /// "Read a.rs, b.rs": what each read looked at, in the code font. A click lists the reads.
    fn reads_line(&self, id: String, calls: &[&ToolCall], cx: &Context<Self>) -> impl IntoElement {
        let key = format!("tool-{id}");
        let targets: Vec<String> = calls.iter().map(|call| self.target(call)).collect();
        let line = theme::row()
            .id(SharedString::from(key.clone()))
            .relative()
            .child(measured(key, Availability::Enabled, &self.controls))
            .flex_wrap()
            .gap_1()
            .child(bold("Read"))
            .child(secondary(targets.join(", "), theme::colors().muted));
        fold_line(line, id, cx)
    }

    /// The reads of an open run, each indented under the run's line.
    fn run_calls(&self, calls: &[&ToolCall], cx: &Context<Self>) -> Div {
        theme::column()
            .pl(theme::scaled(CALL_INDENT))
            .pt_1()
            .gap_1()
            .children(calls.iter().map(|call| self.indented_call(call, cx)))
    }

    pub(super) fn waits_on_permission(&self, call: &ToolCall) -> bool {
        self.snapshot
            .pending_permissions
            .iter()
            .any(|request| request.tool_call_id == call.id)
    }

    /// A read inside an open run: its own dot, then its line and details.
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

    /// Whether `call`'s details show: by default for its kind, the other way once clicked, and
    /// always while it waits on permission.
    fn call_open(&self, call: &ToolCall) -> bool {
        let clicked = self.open.contains(&format!("call-{}", call.id));
        self.waits_on_permission(call) || (opens_by_default(call) != clicked)
    }

    /// One call: the tool in bold, then what it worked on; its details under it when open.
    fn call(&self, call: &ToolCall, cx: &Context<Self>) -> Div {
        let id = format!("call-{}", call.id);
        let open = self.call_open(call);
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
        let key = format!("tool-{}", call.id);
        let line = div()
            .id(SharedString::from(key.clone()))
            .relative()
            .child(measured(key, Availability::Enabled, &self.controls))
            .whitespace_normal()
            .tooltip(hint(tool_label(&call.status)))
            .child(self.call_heading(call));
        fold_line(line, id, cx)
    }

    /// The bold tool, then its target, which is red for a failed call.
    fn call_heading(&self, call: &ToolCall) -> Div {
        let colors = theme::colors();
        let color = if call.status == "failed" {
            colors.error
        } else {
            colors.muted
        };
        theme::row()
            .items_start()
            .gap_1()
            .child(bold(call_kind(call)))
            .child(secondary(self.target(call), color))
    }

    /// What the call worked on: the file it names (relative to the project), else its title
    /// without the tool's own name in front.
    fn target(&self, call: &ToolCall) -> String {
        if let Some(path) = call.locations.first() {
            return shown_path(path, &self.root);
        }
        title_after_kind(call)
    }
}

fn bold(text: impl Into<SharedString>) -> Div {
    div()
        .flex_shrink_0()
        .font_weight(FontWeight::BOLD)
        .text_color(rgb(theme::colors().text))
        .child(text.into())
}

/// The target in the code font, a size smaller, as the extension sets it.
fn secondary(text: String, color: u32) -> Div {
    div()
        .flex_1()
        .min_w_0()
        .pt(theme::scaled(1.))
        .font_family(theme::code_font())
        .text_size(theme::scaled(theme::TINY_TEXT))
        .text_color(rgb(color))
        .child(text)
}
