/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/29 00:11:23.161627
+ Revised: 	2026/12/02 16:35:29.196715
*/

//! Messages sent while the agent works: they wait here, oldest first, and go out one at a time
//! once the agent is ready, as the Claude Code extension for VS Code queues them.
//!
//! Doesn't own: when a queued message is sent (`sending.rs`) or how the queue is drawn
//! (`agent_layout/queued.rs`).

#[cfg(test)]
mod tests;

use super::context::SentContext;
use orin_agents::ImageAttachment;
use std::collections::VecDeque;

/// The most messages that can wait, so a stuck key can't build an endless list.
pub const MAX_QUEUED: usize = 20;

/// A message as written: its text, the images attached to it, and the open file (and its
/// selected lines) that go with it, as the chip showed them when it was written.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Draft {
    pub text: String,
    pub images: Vec<ImageAttachment>,
    pub context: Option<SentContext>,
}

impl Draft {
    pub fn text(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            ..Self::default()
        }
    }

    /// Nothing to tell the agent: no image, and only spaces and line breaks.
    pub fn is_blank(&self) -> bool {
        self.images.is_empty() && self.text.trim().is_empty()
    }
}

/// Why a message couldn't join the queue.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refused {
    /// No image, and only spaces and line breaks: nothing to tell the agent.
    Blank,
    /// `MAX_QUEUED` messages already wait.
    Full,
}

/// The waiting messages, and whether sending them stopped on a refusal.
#[derive(Debug, Default)]
pub struct PromptQueue {
    messages: VecDeque<Draft>,
    /// A queued message was refused: nothing more goes out until the user presses Send.
    paused: bool,
}

impl PromptQueue {
    /// Add `text` at the end of the queue.
    pub fn push(&mut self, draft: Draft) -> Result<(), Refused> {
        if draft.is_blank() {
            return Err(Refused::Blank);
        }
        if self.is_full() {
            return Err(Refused::Full);
        }
        self.messages.push_back(draft);
        Ok(())
    }

    /// The oldest message, taken out to be sent; `None` when the queue is empty or paused.
    pub fn next_to_send(&mut self) -> Option<Draft> {
        if self.paused {
            return None;
        }
        self.messages.pop_front()
    }

    /// Put back a message whose sending was refused, first in line, and stop sending.
    pub fn refused(&mut self, draft: Draft) {
        self.messages.push_front(draft);
        self.paused = true;
    }

    /// Stop sending until the user presses Send: the next message couldn't go.
    pub fn pause(&mut self) {
        self.paused = true;
    }

    /// Go on sending after a refusal: the user pressed Send.
    pub fn resume(&mut self) {
        self.paused = false;
    }

    /// Take the message at `index` out, to be edited in the message box.
    pub fn take(&mut self, index: usize) -> Option<Draft> {
        self.messages.remove(index)
    }

    pub fn messages(&self) -> impl ExactSizeIterator<Item = &Draft> {
        self.messages.iter()
    }

    pub fn len(&self) -> usize {
        self.messages.len()
    }

    pub fn is_empty(&self) -> bool {
        self.messages.is_empty()
    }

    pub fn is_full(&self) -> bool {
        self.messages.len() >= MAX_QUEUED
    }

    pub fn is_paused(&self) -> bool {
        self.paused
    }
}
