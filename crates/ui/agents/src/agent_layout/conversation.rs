/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/16 12:25:38.968436
+ Revised: 	2026/12/27 04:03:55.346423
*/

//! The conversation: messages and tool calls in the order they happened, as a timeline, folded
//! as the Claude Code extension for VS Code folds it. Each tool call is a line of its own, a run
//! of finished reads one line (`tool_run.rs`); reasoning is "Thought for Ns" (`reasoning.rs`);
//! and the user's messages are full-width boxes, cut with "Show more" when long (`timeline.rs`).
//!
//! It is drawn as a virtual list over the rows of `rows.rs`: only the rows on screen are laid
//! out each frame, so a long reply streaming in costs what a short one does.

use super::{
    Greeting,
    press::fold_line,
    rows::Row,
    switch_marks::switch_marker,
    timeline::{notice, shown_message, timeline_row, user_box},
};
use crate::agent_view::row_focus::row_key;
use crate::{
    agent_details::tool_text::Fold,
    agent_view::AgentView,
    controls::{Availability, measured, reveals_in_list},
    markdown_view::message_block,
    texts::conversation as texts,
    theme,
};
use gpui::{AnyElement, Context, KeyDownEvent, SharedString, Window, div, list, prelude::*, rgb};
use orin_agents::{AgentMessage, AgentStatus, ToolCall};

/// The ring on the row with the keyboard, as the controls list names it.
const ROW_RING: &str = "conversation-row-ring";
/// The conversation's side padding, as VS Code's chat.
const SIDE_PADDING: f32 = 16.0;

/// The note in a conversation where nothing has been said, for an agent in `status`.
pub fn empty_note(status: AgentStatus) -> &'static str {
    match status {
        AgentStatus::Starting => texts::starting(),
        AgentStatus::AuthRequired => texts::sign_in_first(),
        AgentStatus::Failed => texts::failed(),
        AgentStatus::Stopped => texts::ended(),
        AgentStatus::Ready
        | AgentStatus::Working
        | AgentStatus::WaitingPermission
        | AgentStatus::Cancelling => texts::no_messages(),
    }
}

/// Whether an agent in `status` can be written to, so an empty conversation says what to do rather
/// than why nothing can be said yet.
fn takes_messages(status: AgentStatus) -> bool {
    matches!(
        status,
        AgentStatus::Ready
            | AgentStatus::Working
            | AgentStatus::WaitingPermission
            | AgentStatus::Cancelling
    )
}

impl AgentView {
    /// Messages and tool calls in the order they happened, then the files the agent changed.
    pub(super) fn conversation(&self, cx: &Context<Self>) -> AnyElement {
        let rows = list(
            self.list.clone(),
            cx.processor(|view, index, window, cx| view.row(index, window, cx)),
        );
        reveals_in_list(theme::column().id("conversation-list"), &self.list)
            .relative()
            .flex_1()
            .w_full()
            .child(rows.flex_1().w_full())
            .children(self.pinned_message(cx))
            .into_any_element()
    }

    /// Row `index` with the space around it: 8 px above each step (and above the first row), none
    /// between the blocks of one reply, and 8 px under the last row.
    fn row(&self, index: usize, window: &Window, cx: &Context<Self>) -> AnyElement {
        let Some(row) = self.rows.get(index) else {
            return div().into_any_element();
        };
        let starts_step = !matches!(row, Row::Reply { block, .. } if *block > 0);
        let last = index + 1 == self.rows.len();
        let element = div()
            .w_full()
            .relative()
            .px(theme::scaled(SIDE_PADDING))
            .when(starts_step, |row| row.pt_2())
            .when(last, |row| row.pb_2())
            .children(self.row_content(row, cx));
        match self.row_handle(index) {
            Some(handle) => self.keyboard_row((element, &handle), window, cx),
            None => element.into_any_element(),
        }
    }

    /// The row with the keyboard: it takes the row keys, and is ringed while it has them. The
    /// ring is drawn over the row, so nothing in it moves.
    fn keyboard_row(
        &self,
        (element, handle): (gpui::Div, &gpui::FocusHandle),
        window: &Window,
        cx: &Context<Self>,
    ) -> AnyElement {
        let ring = handle.is_focused(window).then(|| {
            div()
                .absolute()
                .inset_0()
                .border_2()
                .rounded(theme::scaled(theme::RADIUS))
                .border_color(rgb(theme::colors().text))
                .child(measured(ROW_RING, Availability::Enabled, &self.controls))
        });
        element
            .track_focus(handle)
            .on_key_down(cx.listener(|view, event: &KeyDownEvent, window, cx| {
                if let Some(key) = row_key(event) {
                    cx.stop_propagation();
                    view.press_row_key(key, window, cx);
                }
            }))
            .children(ring)
            .into_any_element()
    }

    fn row_content(&self, row: &Row, cx: &Context<Self>) -> Option<AnyElement> {
        let messages = &self.snapshot.messages;
        match row {
            Row::Empty => Some(self.empty_conversation()),
            Row::Tools { calls, .. } => {
                let run: Vec<&ToolCall> = self
                    .snapshot
                    .tool_calls
                    .get(calls.clone())?
                    .iter()
                    .map(|call| &**call)
                    .collect();
                Some(self.tool_run(&run, cx))
            }
            Row::User(index) => Some(self.user_message(*index, messages.get(*index)?, cx)),
            Row::Thought(index) => Some(self.reasoning(*index, messages.get(*index)?, cx)),
            Row::Notice(index) => Some(notice(&messages.get(*index)?.text)),
            Row::Switch(index) => Some(switch_marker(messages.get(*index)?)),
            Row::Reply { message, block } => Some(self.reply_block(*message, *block, cx)),
            Row::Changed => self.changed_files(cx),
            Row::Day(index) => {
                let sent = messages.get(*index)?.started?;
                let (today, zone) = super::day_line::today();
                let day = super::rows::local_date(sent, &zone)?;
                Some(super::day_line::day_line(day, today))
            }
            Row::Steps { turn, count } => {
                // The turn under way: no message after its line.
                let after = self.rows.iter().skip_while(|shown| *shown != row).skip(1);
                let last = !after.into_iter().any(|shown| matches!(shown, Row::User(_)));
                Some(self.steps_line((*turn, *count, last), cx))
            }
        }
    }

    /// The user's message at `index`: cut after its first lines with "Show more" (then "Show
    /// less"), and the images sent with it.
    fn user_message(&self, index: usize, message: &AgentMessage, cx: &Context<Self>) -> AnyElement {
        let fold = self.fold_of(&format!("user-{index}"));
        let (text, _) = shown_message(&message.text, fold);
        let (_, long) = shown_message(&message.text, Fold::Collapsed);
        let more = long.then(|| self.show_more(index, fold, cx));
        let images = self
            .sent_images(index, message, cx)
            .map(IntoElement::into_any_element);
        let sent = match self.chat.message_times {
            orin_settings::MessageTimes::Shown => message.started,
            orin_settings::MessageTimes::Hidden => None,
        };
        user_box(&text, sent, more.into_iter().chain(images))
    }

    /// "Show more" under a cut message, "Show less" once it is open.
    fn show_more(&self, index: usize, fold: Fold, cx: &Context<Self>) -> AnyElement {
        let label = match fold {
            Fold::Expanded => texts::show_less(),
            Fold::Collapsed => texts::show_more(),
        };
        let id = format!("user-{index}");
        let key = format!("user-more-{index}");
        let line = div()
            .id(SharedString::from(key.clone()))
            .relative()
            .mt_1()
            .child(measured(key, Availability::Enabled, &self.controls))
            .text_size(theme::scaled(theme::SMALL_TEXT))
            .text_color(rgb(theme::colors().muted))
            .child(label);
        fold_line(line, id, cx).into_any_element()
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

    /// What a conversation shows before anything is said: a chat that can be written to greets;
    /// otherwise a note on what to do, or why nothing can be said yet.
    fn empty_conversation(&self) -> AnyElement {
        let note = empty_note(self.snapshot.status);
        if self.greeting == Greeting::Chat && takes_messages(self.snapshot.status) {
            return self.chat_greeting().into_any_element();
        }
        div()
            .text_size(theme::scaled(theme::SMALL_TEXT))
            .text_color(rgb(theme::colors().muted))
            .whitespace_normal()
            .child(note)
            .into_any_element()
    }
}
