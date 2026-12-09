/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/29 00:11:23.768433
+ Revised: 	2026/12/02 16:35:29.292302
*/

//! Sending what the user writes: at once while the agent is ready, otherwise into the queue,
//! whose messages go out one at a time as the agent becomes ready again.
//!
//! Doesn't own: the queue itself (`queue.rs`), the images attached (`attaching.rs`) or how the
//! queue is drawn (`agent_layout/queued.rs`).

use super::{
    AgentView, TextValue,
    queue::{Draft, Refused},
    requests::PROMPT,
    save_gate::Held,
};
use gpui::{App, Context};
use orin_agents::{AgentStatus, Prompt, mentions};
use orin_editor::EditorBuffer;

/// What Send says when the queue can take no more.
pub const QUEUE_FULL: &str = "The queue is full (20 messages). Wait for the agent, or remove one.";

/// Whether a message written for an agent in `status` waits in the queue: the agent will be ready
/// once it has started or ended its turn.
pub fn waits_in_queue(status: AgentStatus) -> bool {
    matches!(
        status,
        AgentStatus::Starting
            | AgentStatus::Working
            | AgentStatus::WaitingPermission
            | AgentStatus::Cancelling
    )
}

impl AgentView {
    /// Enter or Send: send the draft, queue it while the agent works, or, with nothing written,
    /// go on sending a queue that stopped on a refusal.
    pub fn send_prompt(&mut self, cx: &mut Context<Self>) {
        let draft = self.draft(cx);
        if draft.is_blank() {
            self.queue.resume();
            self.send_queued(cx);
        } else if self.must_queue() {
            self.queue_draft(draft, cx);
        } else if self.snapshot.status == AgentStatus::Ready && self.may_send(Held::Draft, cx) {
            self.send_draft_now(cx);
        }
        cx.notify();
    }

    /// Send what the box holds, and empty it once the agent took it.
    pub(super) fn send_draft_now(&mut self, cx: &mut Context<Self>) {
        let draft = self.draft(cx);
        if self.send_draft(draft) {
            self.forget_switch_failure();
            self.clear_draft(cx);
        }
    }

    /// Send `text` as a message of the user's, as if typed; `false`, with the reason shown, when
    /// the agent can't take it now.
    pub fn send_text(&mut self, text: &str, cx: &mut Context<Self>) -> bool {
        let sent = self.ask(&PROMPT, |session| session.prompt(text));
        self.sending.since_snapshot |= sent;
        cx.notify();
        sent
    }

    /// What the message box holds: its text, the images attached, and what the chip says goes
    /// with it.
    pub fn draft(&self, cx: &App) -> Draft {
        Draft {
            text: self.composer.read(cx).buffer().text().to_owned(),
            images: self.attached.clone(),
            context: self.sent_context(cx),
        }
    }

    /// The draft waits: the agent is busy or moving to another engine, or messages queued before
    /// it go first.
    fn must_queue(&self) -> bool {
        let status = self.snapshot.status;
        let others_first = status == AgentStatus::Ready && !self.queue.is_empty();
        self.waits_for_agent() || self.sending.since_snapshot || others_first
    }

    /// Messages wait for the agent: it is busy or starting, or the conversation is moving to
    /// another engine.
    pub(crate) fn waits_for_agent(&self) -> bool {
        waits_in_queue(self.snapshot.status) || self.switching_to().is_some()
    }

    /// Queue `text` as a message of the user's, behind those already waiting, leaving what the
    /// box holds alone; it goes at once when the agent is ready and nothing waits.
    pub fn queue_message(&mut self, text: String, cx: &mut Context<Self>) {
        match self.queue.push(Draft::text(text)) {
            Ok(()) => {
                self.queue.resume();
                self.send_queued(cx);
            }
            Err(Refused::Full) => self.error = Some(QUEUE_FULL.to_owned()),
            Err(Refused::Blank) => {}
        }
        cx.notify();
    }

    fn queue_draft(&mut self, draft: Draft, cx: &mut Context<Self>) {
        match self.queue.push(draft) {
            Ok(()) => {
                tracing::debug!(target: "orin::agents", waiting = self.queue.len(), "message queued");
                self.queue.resume();
                self.clear_draft(cx);
                self.send_queued(cx);
            }
            Err(Refused::Full) => self.error = Some(QUEUE_FULL.to_owned()),
            Err(Refused::Blank) => {}
        }
    }

    /// Send the oldest queued message when the agent can take it; a refusal puts it back first and
    /// stops the queue until the user presses Send.
    pub(super) fn send_queued(&mut self, cx: &mut Context<Self>) {
        let waiting = !self.queue.is_empty() && !self.queue.is_paused();
        if self.can_take_queued() && waiting && self.may_send(Held::Queue, cx) {
            self.send_queued_now(cx);
        }
    }

    /// The agent can take the queue's next message now.
    fn can_take_queued(&self) -> bool {
        let switching = self.switching_to().is_some();
        self.snapshot.status == AgentStatus::Ready && !self.sending.since_snapshot && !switching
    }

    /// Send the queue's next message.
    pub(super) fn send_queued_now(&mut self, cx: &mut Context<Self>) {
        if !self.can_take_queued() {
            return;
        }
        let Some(draft) = self.queue.next_to_send() else {
            return;
        };
        if self.send_draft(draft.clone()) {
            tracing::debug!(target: "orin::agents", waiting = self.queue.len(), "queued message sent");
        } else {
            self.queue.refused(draft);
        }
        cx.notify();
    }

    /// A message went: with Settings › Agents' choice on, the conversation shows its end and the
    /// next snapshot keeps it there, wherever the list was scrolled.
    pub(super) fn after_sending(&mut self) {
        if self.chat.on_send == orin_settings::SendScroll::ToEnd {
            self.scroll_to_end();
            self.reading.follow_next = true;
        }
    }

    /// Give `draft` to the agent; `false`, with the reason shown, when it was refused.
    fn send_draft(&mut self, draft: Draft) -> bool {
        let prompt = self.prompt_of(draft);
        let sent = self.ask(&PROMPT, |session| session.send(prompt));
        // The snapshot still reads Ready until the next one arrives: nothing more goes until then.
        self.sending.since_snapshot |= sent;
        if sent {
            self.after_sending();
        }
        sent
    }

    /// The message `draft` makes, with a link to each project file or folder it mentions, found
    /// now rather than when it was queued, then the open file and its selected lines.
    pub(super) fn prompt_of(&self, draft: Draft) -> Prompt {
        let Draft {
            text,
            images,
            context,
        } = draft;
        let links = mentions::links(&self.root, &text);
        if !links.is_empty() {
            tracing::debug!(target: "orin::agents", links = links.len(), "mentioned files linked");
        }
        let mut prompt = Prompt {
            text,
            images,
            links,
            ..Prompt::default()
        };
        self.add_context(&mut prompt, context);
        prompt
    }

    /// Empty the message box and its images; a document the chip's × left out goes with the
    /// next message again.
    fn clear_draft(&mut self, cx: &mut Context<Self>) {
        self.attached.clear();
        self.context_sent();
        self.set_draft_text(String::new(), cx);
    }

    pub(super) fn set_draft_text(&mut self, text: String, cx: &mut Context<Self>) {
        self.composer.update(cx, |editor, cx| {
            editor.value = TextValue::Prompt(EditorBuffer::new(text));
            cx.notify();
        });
    }
}
