// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 12:25:39.570086
//+ Revised: 	2026/11/29 18:34:14.356833
// -----------------------------------------------------------------------------

//! Replies parsed as Markdown only where they changed, and a word and colour for every status.

use super::*;
use orin_agents::{AgentMessage, MessageRole};
use orin_markdown::Block;
use std::rc::Rc;
use std::sync::Arc;

fn message(role: MessageRole, text: &str) -> AgentMessage {
    AgentMessage::new(role, text)
}

#[test]
fn unit_only_changed_replies_are_parsed_again() {
    let first: Vec<Arc<AgentMessage>> = vec![
        message(MessageRole::User, "**not parsed**"),
        message(MessageRole::Agent, "# Title"),
        message(MessageRole::Agent, "streaming"),
    ]
    .into_iter()
    .map(Arc::new)
    .collect();
    let parsed = parsed_replies(&[], Vec::new(), &first);
    assert_eq!(parsed.len(), 3);
    assert!(
        parsed[0].blocks.is_empty(),
        "the user's text is shown as written"
    );
    assert!(matches!(parsed[1].blocks[0], Block::Heading(1, _)));

    let mut second = first.clone();
    Arc::make_mut(&mut second[2])
        .text
        .push_str(" more\n\n- item");
    second.push(message(MessageRole::Thought, "thinking").into());
    let kept = parsed[1].blocks.clone();
    let updated = parsed_replies(&first, parsed, &second);
    assert_eq!(updated.len(), 4);
    assert!(
        Rc::ptr_eq(&kept, &updated[1].blocks),
        "an unchanged reply keeps its blocks"
    );
    assert_eq!(
        updated[2].blocks.len(),
        2,
        "the streamed reply is parsed again"
    );
    assert!(
        updated[3].blocks.is_empty(),
        "reasoning is shown as written"
    );

    // A shorter conversation (a new session's first snapshot) drops the stale replies.
    let shorter = parsed_replies(&second, updated, &second[..1]);
    assert_eq!(shorter.len(), 1);
}

#[test]
fn unit_every_status_has_a_label_and_a_colour() {
    for status in [
        AgentStatus::Starting,
        AgentStatus::Ready,
        AgentStatus::Working,
        AgentStatus::WaitingPermission,
        AgentStatus::Cancelling,
        AgentStatus::AuthRequired,
        AgentStatus::Failed,
        AgentStatus::Stopped,
    ] {
        assert!(!status_label(status).is_empty());
        assert_ne!(status_color(status), 0);
    }
    assert_ne!(
        status_color(AgentStatus::Ready),
        status_color(AgentStatus::WaitingPermission),
        "an agent waiting on you never looks idle"
    );
}
