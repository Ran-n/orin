/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/01 03:18:52.016882
+ Revised: 	2026/12/02 16:35:24.726026
*/

//! Taking over another session's conversation when it moves to this session's engine: its
//! messages, tool calls and changed files, and the folders of the images sent in it.
//!
//! Doesn't own: handing the new engine the conversation (`controls.rs`).

use super::*;

impl AgentSession {
    /// Go on with `earlier`'s conversation here, after a line that marks the switch. The images
    /// sent in it now belong to this session, which deletes them when it stops; `earlier` no
    /// longer does.
    pub fn take_conversation(&mut self, earlier: &mut AgentSession) {
        let conversation = earlier.snapshot();
        self.images.append(&mut earlier.images);
        lock(&self.state).carry_on_from(&conversation);
        tracing::info!(
            target: "orin::agents",
            from = conversation.provider.label(),
            to = lock(&self.state).provider.label(),
            "conversation carried over to another engine"
        );
    }
}
