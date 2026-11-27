// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 00:13:04.613745
//+ Revised: 	2026/11/24 07:48:35.691899
// -----------------------------------------------------------------------------

//! The agent's reasoning, folded to one line as VS Code shows it: "Thought for 4s" (or
//! "Thinking…" while it still is), a click shows the text.

use super::{press::fold_line, timeline::timeline_row};
use crate::{
    agent_view::AgentView,
    controls::{Availability, measured},
    theme,
};
use gpui::{AnyElement, Context, Div, IntoElement, SharedString, div, prelude::*, rgb};
use orin_agents::{AgentMessage, AgentSnapshot};

/// Whether the agent is still reasoning or has ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Thinking {
    Ongoing,
    Ended,
}

/// The reasoning at `index` of `snapshot` is still going: it is the last message, unfinished, in a
/// turn.
pub fn thinking_in(snapshot: &AgentSnapshot, index: usize, message: &AgentMessage) -> Thinking {
    let last = index + 1 == snapshot.messages.len();
    if last && message.finished.is_none() && snapshot.is_busy() {
        Thinking::Ongoing
    } else {
        Thinking::Ended
    }
}

/// The words on a reasoning run's line.
pub fn thought_label(message: &AgentMessage, thinking: Thinking) -> String {
    match message.thought_seconds() {
        Some(seconds) => format!("Thought for {seconds}s"),
        None if thinking == Thinking::Ongoing => "Thinking…".to_owned(),
        // Saved before Orin timed reasoning, or ended without a closing update.
        None => "Thought".to_owned(),
    }
}

impl AgentView {
    /// The reasoning at `index`, folded unless opened.
    pub(super) fn reasoning(
        &self,
        index: usize,
        message: &AgentMessage,
        cx: &Context<Self>,
    ) -> AnyElement {
        let id = format!("thought-{index}");
        let open = self.open.contains(&id);
        let thinking = self.thinking(index, message);
        let text = open.then(|| thought_text(message));
        let label = thought_label(message, thinking);
        timeline_row(
            Some(thought_dot(thinking)),
            theme::column()
                .text_size(theme::scaled(theme::SMALL_TEXT))
                .child(self.thought_line(id, label, cx))
                .children(text),
        )
        .into_any_element()
    }

    fn thinking(&self, index: usize, message: &AgentMessage) -> Thinking {
        thinking_in(&self.snapshot, index, message)
    }

    /// The one-line summary, reading `label`, that toggles the reasoning open or shut.
    fn thought_line(&self, id: String, label: String, cx: &Context<Self>) -> impl IntoElement {
        let colors = theme::colors();
        let line = div()
            .id(SharedString::from(id.clone()))
            .relative()
            .child(measured(id.clone(), Availability::Enabled, &self.controls))
            .text_color(rgb(colors.muted))
            .child(label);
        fold_line(line, id, cx)
    }
}

/// The opened reasoning text, trimmed, in italics.
fn thought_text(message: &AgentMessage) -> Div {
    div()
        .pt_1()
        .whitespace_normal()
        .italic()
        .text_color(rgb(theme::colors().muted))
        .child(message.text.trim().to_owned())
}

/// The dot is accent while the reasoning is still going, faint once it has ended.
fn thought_dot(thinking: Thinking) -> u32 {
    let colors = theme::colors();
    if thinking == Thinking::Ongoing {
        colors.accent
    } else {
        colors.faint
    }
}
