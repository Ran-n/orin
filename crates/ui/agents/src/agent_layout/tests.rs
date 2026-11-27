// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 00:13:04.685877
//+ Revised: 	2026/11/24 07:48:35.964853
// -----------------------------------------------------------------------------

//! The words the folded conversation is drawn with.

use super::{
    conversation::empty_note,
    reasoning::{Thinking, thought_label},
    tool_run::{call_kind, run_dot},
};
use orin_agents::{AgentMessage, AgentStatus, MessageRole, RunState, ToolCall};
use std::time::{Duration, SystemTime};

fn call(kind: &str, title: &str) -> ToolCall {
    ToolCall {
        kind: kind.to_owned(),
        title: title.to_owned(),
        ..ToolCall::default()
    }
}

#[test]
fn unit_reasoning_reads_how_long_it_took() {
    let mut thought = AgentMessage::new(MessageRole::Thought, "weighing it");
    assert_eq!(thought_label(&thought, Thinking::Ongoing), "Thinking…");
    assert_eq!(
        thought_label(&thought, Thinking::Ended),
        "Thought",
        "untimed reasoning still has a line"
    );
    let started = SystemTime::UNIX_EPOCH + Duration::from_secs(100);
    thought.started = Some(started);
    thought.finished = Some(started + Duration::from_millis(3_600));
    assert_eq!(thought_label(&thought, Thinking::Ended), "Thought for 4s");
}

#[test]
fn regression_an_empty_conversation_only_asks_for_a_task_it_can_take() {
    let task = empty_note(AgentStatus::Ready);
    for status in [
        AgentStatus::Starting,
        AgentStatus::AuthRequired,
        AgentStatus::Failed,
        AgentStatus::Stopped,
    ] {
        assert_ne!(empty_note(status), task, "{status:?}");
    }
}

#[test]
fn regression_a_call_left_unfinished_looks_neither_running_nor_done() {
    let stopped = run_dot(RunState::Stopped);
    for other in [RunState::Running, RunState::Failed, RunState::Done] {
        assert_ne!(stopped, run_dot(other), "{other:?}");
    }
}

#[test]
fn unit_a_call_is_named_by_its_kind_or_its_first_word() {
    assert_eq!(call_kind(&call("execute", "Run the tests")), "Execute");
    assert_eq!(call_kind(&call("", "bash cargo test")), "Bash");
    assert_eq!(call_kind(&call("", "")), "Tool");
}
