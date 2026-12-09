// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/29 00:11:24.374046
//+ Revised: 	2026/11/29 03:45:41.146202
// -----------------------------------------------------------------------------

//! The messages waiting to be sent, just above the message box: each on one line with Edit and
//! Remove, and why they wait when the agent can no longer take them.

use crate::{
    agent_view::{
        AgentView,
        queue::{Draft, PromptQueue},
    },
    assets::Icon,
    controls::ControlSpec,
    theme,
};
use gpui::{AnyElement, Context, Div, div, prelude::*, rgb};
use orin_agents::AgentStatus;

/// The tallest the queue grows before it scrolls: about five rows, so a full queue of 20 never
/// pushes the conversation off a short window.
pub const QUEUE_MAX_HEIGHT: f32 = 140.0;

/// Why queued messages stay, once the session can no longer send them.
pub const NOT_SENT: &str = "Not sent: the session ended. Edit a message to copy it out.";
/// Why they stay after a refusal: the reason is shown above the box.
pub const PAUSED: &str = "Sending stopped after a refusal. Press Send to go on.";

/// The note over the queue, when it doesn't go out by itself.
pub fn queue_note(status: AgentStatus, queue: &PromptQueue) -> Option<&'static str> {
    match status {
        AgentStatus::Stopped | AgentStatus::Failed => Some(NOT_SENT),
        _ if queue.is_paused() => Some(PAUSED),
        _ => None,
    }
}

impl AgentView {
    /// The queue, oldest first, when anything waits.
    pub(super) fn queued_messages(&self, cx: &Context<Self>) -> Option<AnyElement> {
        if self.queue.is_empty() {
            return None;
        }
        let colors = theme::colors();
        let note = queue_note(self.snapshot.status, &self.queue);
        let rows: Vec<AnyElement> = self
            .queue
            .messages()
            .enumerate()
            .map(|(index, draft)| self.queued_row(index, draft, cx))
            .collect();
        let list = theme::column()
            .id("queued-messages")
            .flex_shrink_0()
            .max_h(theme::scaled(QUEUE_MAX_HEIGHT))
            .overflow_y_scroll()
            .mx_3()
            .mb_2()
            .rounded(theme::scaled(theme::RADIUS))
            .border_1()
            .border_color(rgb(colors.border))
            .bg(rgb(colors.panel))
            .children(note.map(note_line))
            .children(rows);
        Some(list.into_any_element())
    }

    /// One waiting message: its first line, "Queued", then Edit and Remove.
    fn queued_row(&self, index: usize, draft: &Draft, cx: &Context<Self>) -> AnyElement {
        let edit = ControlSpec::new(format!("queued-edit-{index}"), &self.controls, cx)
            .tooltip("Edit: back into the message box")
            .icon(Icon::EditSource, move |view, _, cx| {
                view.edit_queued(index, cx)
            });
        let remove = ControlSpec::new(format!("queued-remove-{index}"), &self.controls, cx)
            .tooltip("Remove without sending")
            .icon(Icon::Close, move |view, _, cx| {
                view.remove_queued(index, cx)
            });
        theme::row()
            .gap_2()
            .px_2()
            .when(index > 0, |row| row.border_t_1())
            .border_color(rgb(theme::colors().border))
            .text_size(theme::scaled(theme::SMALL_TEXT))
            .child(first_line(&draft.text))
            .children(image_count(draft.images.len()))
            .child(queued_label())
            .child(edit)
            .child(remove)
            .into_any_element()
    }
}

/// The message's first line, cut with "…" where the row ends.
fn first_line(text: &str) -> Div {
    let line = text.trim().lines().next().unwrap_or_default().to_owned();
    div()
        .flex_1()
        .min_w_0()
        .overflow_hidden()
        .whitespace_nowrap()
        .text_ellipsis()
        .text_color(rgb(theme::colors().soft_text))
        .child(line)
}

/// "+2 images" beside a queued message that carries any.
fn image_count(images: usize) -> Option<Div> {
    let words = match images {
        0 => return None,
        1 => "+1 image".to_owned(),
        count => format!("+{count} images"),
    };
    let label = div()
        .flex_shrink_0()
        .text_size(theme::scaled(theme::TINY_TEXT))
        .text_color(rgb(theme::colors().muted))
        .child(words);
    Some(label)
}

fn queued_label() -> Div {
    div()
        .flex_shrink_0()
        .text_size(theme::scaled(theme::TINY_TEXT))
        .text_color(rgb(theme::colors().faint))
        .child("Queued")
}

fn note_line(note: &'static str) -> Div {
    div()
        .px_2()
        .py_1()
        .border_b_1()
        .border_color(rgb(theme::colors().border))
        .whitespace_normal()
        .text_size(theme::scaled(theme::TINY_TEXT))
        .text_color(rgb(theme::colors().warning))
        .child(note)
}
