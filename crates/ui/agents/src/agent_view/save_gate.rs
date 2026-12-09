/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 16:35:20.830637
+ Revised: 	2026/12/02 16:35:20.830637
*/

//! Saving the open documents before a message goes (Settings › Agents › Save open files before
//! sending): the message is held while the window saves them, goes once they are on disk, and
//! stays (in the box, or first in the queue) with the reason when one can't be saved.
//!
//! Doesn't own: the saves themselves (`orin-ui-workspace` `workspace/send_saves.rs`).

use super::{AgentAction, AgentView};
use gpui::Context;
use orin_settings::BeforeSend;

/// Which message waits for the saves: the one in the box, or the queue's next.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Held {
    Draft,
    Queue,
}

/// Whether this view's messages wait for the project's documents to be saved: a project's
/// sessions do, a chat's (which has no project) don't.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SavesFirst {
    Yes,
    #[default]
    No,
}

/// Where the view is in sending: a message gone since the last snapshot, and one held for the
/// saves.
#[derive(Default)]
pub struct Sending {
    /// A message went to the session after the last snapshot, which still reads Ready.
    pub(super) since_snapshot: bool,
    pub(super) held: Option<Held>,
    pub saves_first: SavesFirst,
}

impl AgentView {
    /// Whether the message `held` names may go now; `false` holds it while the window saves the
    /// open documents (or while an earlier message is held).
    pub(super) fn may_send(&mut self, held: Held, cx: &mut Context<Self>) -> bool {
        if self.sending.held.is_some() {
            return false;
        }
        // Read now: the copy in `chat` follows the settings only once the view is next polled.
        let before_send = (self.chat_from)(cx).before_send;
        let saves =
            self.sending.saves_first == SavesFirst::Yes && before_send == BeforeSend::SaveFiles;
        if !saves {
            return true;
        }
        tracing::debug!(target: "orin::agents", ?held, "message held for the saves");
        self.sending.held = Some(held);
        cx.emit(AgentAction::SaveBeforeSend);
        cx.notify();
        false
    }

    /// A message is held until the open documents are saved.
    pub fn holds_message(&self) -> bool {
        self.sending.held.is_some()
    }

    /// The documents are on disk: the held message goes.
    pub fn saves_done(&mut self, cx: &mut Context<Self>) {
        match self.sending.held.take() {
            Some(Held::Draft) => self.send_draft_now(cx),
            Some(Held::Queue) => self.send_queued_now(cx),
            None => {}
        }
        cx.notify();
    }

    /// A document couldn't be saved: the held message stays, with `why`.
    pub fn saves_failed(&mut self, why: &str, cx: &mut Context<Self>) {
        if self.sending.held.take().is_some() {
            tracing::warn!(target: "orin::agents", why, "message held: a document wasn't saved");
            self.queue.pause();
            self.error = Some(why.to_owned());
            cx.notify();
        }
    }
}
