/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/01 05:58:31.163271
+ Revised: 	2026/12/02 16:35:29.107100
*/

//! What becomes of the draft besides being sent: moved to another session, taken back out of
//! the queue, or dropped with a chat whose window was closed.

use super::AgentView;
use gpui::{App, Context};

impl AgentView {
    /// The text in the box, when it is all there is to move to another session: no images
    /// attached, none queued.
    pub fn movable_draft(&self, cx: &App) -> Option<String> {
        (self.attached.is_empty() && self.queue.is_empty())
            .then(|| self.composer.read(cx).buffer().text().to_owned())
    }

    /// Put `text`, moved from another session, in the box.
    pub fn restore_draft(&mut self, text: String, cx: &mut Context<Self>) {
        if !text.is_empty() {
            self.set_draft_text(text, cx);
        }
    }

    /// Edit a queued message: it leaves the queue, and its text and images go back in the box,
    /// after what is already there.
    pub fn edit_queued(&mut self, index: usize, cx: &mut Context<Self>) {
        let Some(queued) = self.queue.take(index) else {
            return;
        };
        let draft = self.composer.read(cx).buffer().text().to_owned();
        let joined = if draft.trim().is_empty() {
            queued.text
        } else {
            format!("{draft}\n{}", queued.text)
        };
        self.attached.extend(queued.images);
        self.set_draft_text(joined, cx);
        cx.notify();
    }

    /// Remove a queued message without sending it.
    pub fn remove_queued(&mut self, index: usize, cx: &mut Context<Self>) {
        if self.queue.take(index).is_some() {
            tracing::debug!(target: "orin::agents", waiting = self.queue.len(), "queued message removed");
        }
        cx.notify();
    }

    /// Drop what waits to be sent: the text in the box, its images, and the queued messages, as a
    /// chat closed with them asked first.
    pub fn discard_draft(&mut self, cx: &mut Context<Self>) {
        while self.queue.take(0).is_some() {}
        self.attached.clear();
        self.set_draft_text(String::new(), cx);
        cx.notify();
    }
}
