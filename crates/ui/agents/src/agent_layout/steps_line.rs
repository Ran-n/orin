/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 16:35:20.442904
+ Revised: 	2026/12/02 16:35:20.442904
*/

//! The focus view's fold line, standing for a turn's hidden steps (tool calls, reasoning and
//! notices): "12 steps", or while that turn is under way, what runs now ("Running Bash: cargo
//! test") or "Thinking…". A click opens the turn's steps as they are drawn in the full view.

use super::{
    press::fold_line,
    timeline::timeline_row,
    tool_words::{call_kind, title_after_kind},
};
use crate::{
    agent_view::AgentView,
    controls::{Availability, measured},
    theme,
};
use gpui::{AnyElement, Context, SharedString, div, prelude::*, rgb};
use orin_agents::{AgentSnapshot, ToolCall};

/// What a running call reports as its status.
const RUNNING: [&str; 2] = ["in_progress", "pending"];

/// The key that opens a turn's steps, as `AgentView::open` holds it.
pub fn steps_key(turn: usize) -> String {
    format!("steps-{turn}")
}

/// "1 step", "12 steps".
pub fn count_words(count: usize) -> String {
    match count {
        1 => "1 step".to_owned(),
        count => format!("{count} steps"),
    }
}

/// What the turn under way is doing: the newest call still running, else thinking. `None` once
/// the agent is idle.
pub fn live_words(snapshot: &AgentSnapshot) -> Option<String> {
    if !snapshot.is_busy() {
        return None;
    }
    let running = snapshot
        .tool_calls
        .iter()
        .rev()
        .find(|call| RUNNING.contains(&call.status.as_str()));
    Some(running.map_or_else(|| "Thinking…".to_owned(), |call| running_words(call)))
}

fn running_words(call: &ToolCall) -> String {
    let target = title_after_kind(call);
    if target.is_empty() {
        format!("Running {}", call_kind(call))
    } else {
        format!("Running {}: {target}", call_kind(call))
    }
}

impl AgentView {
    /// The fold line for turn `turn` and its `count` hidden steps; the last turn says what runs
    /// while the agent works.
    pub(super) fn steps_line(
        &self,
        (turn, count, last): (usize, usize, bool),
        cx: &Context<Self>,
    ) -> AnyElement {
        let live = last.then(|| live_words(&self.snapshot)).flatten();
        let words = live.unwrap_or_else(|| count_words(count));
        let key = steps_key(turn);
        let line = div()
            .id(SharedString::from(key.clone()))
            .relative()
            .text_size(theme::scaled(theme::SMALL_TEXT))
            .text_color(rgb(theme::colors().muted))
            .child(measured(key.clone(), Availability::Enabled, &self.controls))
            .child(words);
        timeline_row(Some(theme::colors().faint), fold_line(line, key, cx)).into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::{count_words, live_words};
    use orin_agents::{AgentSnapshot, AgentStatus, Provider, ToolCall};
    use std::sync::Arc;

    fn call(kind: &str, title: &str, status: &str) -> Arc<ToolCall> {
        Arc::new(ToolCall {
            kind: kind.into(),
            title: title.into(),
            status: status.into(),
            ..ToolCall::default()
        })
    }

    #[test]
    fn unit_the_count_reads_step_or_steps() {
        assert_eq!(count_words(1), "1 step");
        assert_eq!(count_words(12), "12 steps");
    }

    #[test]
    fn unit_the_live_line_names_the_newest_running_call_or_thinking() {
        let mut snapshot = AgentSnapshot::new(Provider::Claude);
        snapshot.status = AgentStatus::Working;
        assert_eq!(live_words(&snapshot).as_deref(), Some("Thinking…"));
        snapshot.tool_calls = vec![
            call("read", "Read src/a.rs", "completed"),
            call("execute", "cargo test", "in_progress"),
        ];
        assert_eq!(
            live_words(&snapshot).as_deref(),
            Some("Running Execute: cargo test")
        );
        snapshot.status = AgentStatus::Ready;
        assert_eq!(live_words(&snapshot), None, "idle: the count shows");
    }
}
