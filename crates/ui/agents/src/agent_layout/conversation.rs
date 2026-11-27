// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 12:25:38.968436
//+ Revised: 	2026/11/24 11:25:46.012779
// -----------------------------------------------------------------------------

//! The conversation: messages and tool calls in the order they happened, as a timeline. Each
//! run of tool calls between two messages is folded into one line (`tool_run.rs`), reasoning
//! into "Thought for Ns" (`reasoning.rs`), and the user's messages are full-width boxes.
//!
//! It is drawn as a virtual list over the rows of `rows.rs`: only the rows on screen are laid
//! out each frame, so a long reply streaming in costs what a short one does.

use super::{
    rows::Row,
    timeline::{notice, timeline_row, user_box},
};
use crate::{
    agent_view::AgentView, controls::reveals_in_list, markdown_view::message_block, theme,
};
use gpui::{AnyElement, Context, Div, div, list, prelude::*, rgb};
use orin_agents::{AgentStatus, ToolCall};

/// The conversation's side padding, as VS Code's chat.
const SIDE_PADDING: f32 = 16.0;
const STARTING: &str =
    "Starting the agent. The first start can take a minute while its adapter is fetched.";
const NO_MESSAGES: &str =
    "Give this agent a task. Its progress, questions, and tool activity will appear here.";
const SIGN_IN_FIRST: &str = "This agent needs you to sign in before it can start.";
const ENDED: &str = "This session has ended. Start a new agent to go on.";
const FAILED: &str = "This session ended before it began. The reason is shown below.";

/// The note in a conversation where nothing has been said, for an agent in `status`.
pub fn empty_note(status: AgentStatus) -> &'static str {
    match status {
        AgentStatus::Starting => STARTING,
        AgentStatus::AuthRequired => SIGN_IN_FIRST,
        AgentStatus::Failed => FAILED,
        AgentStatus::Stopped => ENDED,
        AgentStatus::Ready
        | AgentStatus::Working
        | AgentStatus::WaitingPermission
        | AgentStatus::Cancelling => NO_MESSAGES,
    }
}

impl AgentView {
    /// Messages and tool calls in the order they happened, then the files the agent changed.
    pub(super) fn conversation(&self, cx: &Context<Self>) -> AnyElement {
        let rows = list(
            self.list.clone(),
            cx.processor(|view, index, _window, cx| view.row(index, cx)),
        );
        reveals_in_list(theme::column().id("conversation-list"), &self.list)
            .flex_1()
            .w_full()
            .child(rows.flex_1().w_full())
            .into_any_element()
    }

    /// Row `index` with the space around it: 8 px above each step (and above the first row), none
    /// between the blocks of one reply, and 8 px under the last row.
    fn row(&self, index: usize, cx: &Context<Self>) -> AnyElement {
        let Some(row) = self.rows.get(index) else {
            return div().into_any_element();
        };
        let starts_step = !matches!(row, Row::Reply { block, .. } if *block > 0);
        let last = index + 1 == self.rows.len();
        div()
            .w_full()
            .px(theme::scaled(SIDE_PADDING))
            .when(starts_step, |row| row.pt_2())
            .when(last, |row| row.pb_2())
            .children(self.row_content(row, cx))
            .into_any_element()
    }

    fn row_content(&self, row: &Row, cx: &Context<Self>) -> Option<AnyElement> {
        let messages = &self.snapshot.messages;
        match row {
            Row::Empty => Some(self.empty_conversation().into_any_element()),
            Row::Tools { after, calls } => {
                let run: Vec<&ToolCall> = self
                    .snapshot
                    .tool_calls
                    .get(calls.clone())?
                    .iter()
                    .collect();
                Some(self.tool_run(*after, &run, cx))
            }
            Row::User(index) => {
                let message = messages.get(*index)?;
                Some(user_box(&message.text, message.started))
            }
            Row::Thought(index) => Some(self.reasoning(*index, messages.get(*index)?, cx)),
            Row::Notice(index) => Some(notice(&messages.get(*index)?.text)),
            Row::Reply { message, block } => Some(self.reply_block(*message, *block, cx)),
            Row::Changed => self.changed_files(cx),
        }
    }

    /// Block `block` of the agent's reply at `message`, on the timeline; the first block carries
    /// the step's dot and the others continue its rail.
    fn reply_block(&self, message: usize, block: usize, cx: &Context<Self>) -> AnyElement {
        let blocks = self
            .replies
            .get(message)
            .map(|reply| reply.blocks.clone())
            .unwrap_or_default();
        let id = format!("reply-{message}");
        let text =
            (block < blocks.len()).then(|| message_block(&blocks, block, &id, self.links(cx)));
        let dot = (block == 0).then(|| theme::colors().text);
        timeline_row(dot, div().children(text)).into_any_element()
    }

    fn empty_conversation(&self) -> Div {
        div()
            .text_size(theme::scaled(theme::SMALL_TEXT))
            .text_color(rgb(theme::colors().muted))
            .whitespace_normal()
            .child(empty_note(self.snapshot.status))
    }
}
