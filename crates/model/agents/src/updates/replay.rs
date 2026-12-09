/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 08:49:27.550387
+ Revised: 	2026/12/02 16:35:25.239242
*/

//! A conversation the agent replays while `session/load` opens an earlier session: its messages
//! arrive as updates, the user's included, but not when they were first said.

use crate::{AgentSnapshot, MessageRole};
use std::sync::Arc;

/// Part of a message the user sent earlier: it goes on the user's last message while that is the
/// last one, as the agent's chunks go on its reply, and starts a message otherwise.
pub(in crate::updates) fn user_chunk(state: &mut AgentSnapshot, text: &str) {
    match state.messages.last_mut() {
        Some(last) if last.role == MessageRole::User => Arc::make_mut(last).text.push_str(text),
        _ => {
            state.user_message(text, Vec::new());
            untimed(state);
        }
    }
}

/// The message just replayed shows without a time: the one it arrived at isn't when it was said.
pub(in crate::updates) fn untimed(state: &mut AgentSnapshot) {
    if let Some(message) = state.messages.last_mut() {
        Arc::make_mut(message).started = None;
    }
}
