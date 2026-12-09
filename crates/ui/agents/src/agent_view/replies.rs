// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 12:25:39.441910
//+ Revised: 	2026/11/29 18:34:14.299690
// -----------------------------------------------------------------------------

//! Agent replies parsed as Markdown, without parsing the whole conversation again each time:
//! an unchanged message keeps its blocks, and a reply that only grew (streaming) is parsed again
//! from its last blocks only. Messages are shared, so an unchanged one is found by its address
//! without comparing its text.

use orin_agents::{AgentMessage, MessageRole};
use orin_markdown::Parsed;
use std::sync::Arc;

/// The parsed replies for `messages`, reusing `parsed` (the replies of `previous`) wherever a
/// message is unchanged: while a reply streams in, only the message being written is parsed
/// again, and only from its last blocks.
pub(super) fn parsed_replies(
    previous: &[Arc<AgentMessage>],
    mut parsed: Vec<Parsed>,
    messages: &[Arc<AgentMessage>],
) -> Vec<Parsed> {
    parsed.truncate(messages.len());
    for (index, message) in messages.iter().enumerate() {
        let known = previous.get(index).zip(parsed.get(index));
        let blocks = match known {
            // `Arc` compares addresses first (its contents are `Eq`), so this costs no text.
            Some((before, _)) if before == message => continue,
            Some((before, blocks)) => parse_grown(blocks, before, message),
            None => parse_message(message),
        };
        if index < parsed.len() {
            parsed[index] = blocks;
        } else {
            parsed.push(blocks);
        }
    }
    parsed
}

/// An agent's reply as Markdown blocks; anything else has no blocks.
fn parse_message(message: &AgentMessage) -> Parsed {
    if message.role == MessageRole::Agent {
        Parsed::new(&message.text)
    } else {
        Parsed::default()
    }
}

/// `message`, which was `before` when it was parsed as `parsed`.
fn parse_grown(parsed: &Parsed, before: &AgentMessage, message: &AgentMessage) -> Parsed {
    if message.role == MessageRole::Agent && before.role == MessageRole::Agent {
        parsed.grown(&before.text, &message.text)
    } else {
        parse_message(message)
    }
}
