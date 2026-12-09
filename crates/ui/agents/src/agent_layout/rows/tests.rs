/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/23 03:28:15.957109
+ Revised: 	2026/12/02 16:35:27.116676
*/

//! The conversation's rows and the part of them a new snapshot changes.

use super::{Built, Row, changed, rows};
use orin_agents::{AgentMessage, AgentSnapshot, AgentStatus, MessageRole, Provider, ToolCall};
use orin_markdown::Parsed;
use std::path::PathBuf;
use std::sync::Arc;

/// A conversation with its replies parsed, and the rows built from both.
struct Conversation {
    snapshot: AgentSnapshot,
    replies: Vec<Parsed>,
    rows: Vec<Row>,
}

impl Conversation {
    fn new(messages: Vec<AgentMessage>, calls: Vec<ToolCall>) -> Self {
        let mut snapshot = AgentSnapshot::new(Provider::Claude);
        snapshot.status = AgentStatus::Ready;
        snapshot.messages = messages.into_iter().map(Arc::new).collect();
        snapshot.tool_calls = calls.into_iter().map(Arc::new).collect();
        let replies = parse(&snapshot.messages);
        let rows = rows(&snapshot, &replies);
        Self {
            snapshot,
            replies,
            rows,
        }
    }

    /// The same conversation after `change`, with its replies parsed again where they changed.
    fn after(&self, change: impl FnOnce(&mut AgentSnapshot)) -> Self {
        let mut snapshot = self.snapshot.clone();
        change(&mut snapshot);
        let replies = snapshot
            .messages
            .iter()
            .enumerate()
            .map(|(index, message)| {
                if self.snapshot.messages.get(index) == Some(message) {
                    self.replies[index].clone()
                } else {
                    parse_one(message)
                }
            })
            .collect::<Vec<_>>();
        let rows = rows(&snapshot, &replies);
        Self {
            snapshot,
            replies,
            rows,
        }
    }

    fn built(&self) -> Built<'_> {
        Built {
            rows: &self.rows,
            snapshot: &self.snapshot,
            replies: &self.replies,
        }
    }
}

fn parse(messages: &[Arc<AgentMessage>]) -> Vec<Parsed> {
    messages.iter().map(|message| parse_one(message)).collect()
}

fn parse_one(message: &AgentMessage) -> Parsed {
    if message.role == MessageRole::Agent {
        Parsed::new(&message.text)
    } else {
        Parsed::default()
    }
}

fn message(role: MessageRole, text: &str) -> AgentMessage {
    AgentMessage::new(role, text)
}

fn call(id: &str, after_message: usize, status: &str) -> ToolCall {
    ToolCall {
        id: id.to_owned(),
        title: format!("Run {id}"),
        status: status.to_owned(),
        after_message,
        ..ToolCall::default()
    }
}

/// A user message, reasoning, a two-paragraph reply with two calls made after it, then a
/// one-paragraph reply.
fn mixed() -> Conversation {
    Conversation::new(
        vec![
            message(MessageRole::User, "Fix the build."),
            message(MessageRole::Thought, "weighing it"),
            message(MessageRole::Agent, "First paragraph.\n\nSecond paragraph."),
            message(MessageRole::Agent, "Done."),
        ],
        vec![call("a", 3, "completed"), call("b", 3, "in_progress")],
    )
}

#[test]
fn unit_rows_follow_the_conversation_with_one_row_per_reply_block() {
    let conversation = mixed();
    assert_eq!(
        conversation.rows,
        vec![
            Row::User(0),
            Row::Thought(1),
            Row::Reply {
                message: 2,
                block: 0
            },
            Row::Reply {
                message: 2,
                block: 1
            },
            Row::Tools {
                after: 3,
                calls: 0..1
            },
            Row::Tools {
                after: 3,
                calls: 1..2
            },
            Row::Reply {
                message: 3,
                block: 0
            },
        ]
    );
}

#[test]
fn unit_an_empty_conversation_has_its_note_and_changed_files_come_last() {
    let empty = Conversation::new(Vec::new(), Vec::new());
    assert_eq!(empty.rows, vec![Row::Empty]);
    let changed_files = mixed().after(|snapshot| {
        snapshot.changed_files = vec![PathBuf::from("src/main.rs")];
    });
    assert_eq!(changed_files.rows.last(), Some(&Row::Changed));
}

#[test]
fn unit_an_empty_reply_keeps_one_row_for_its_dot() {
    let conversation = Conversation::new(vec![message(MessageRole::Agent, "")], Vec::new());
    assert_eq!(
        conversation.rows,
        vec![Row::Reply {
            message: 0,
            block: 0
        }]
    );
}

#[test]
fn unit_an_unchanged_snapshot_changes_no_row() {
    let before = mixed();
    let after = before.after(|_| {});
    let (range, count) = changed(before.built(), after.built());
    assert!(range.is_empty(), "no row is replaced: {range:?}");
    assert_eq!(count, 0);
}

#[test]
fn unit_a_streamed_reply_changes_only_its_last_block() {
    let before = Conversation::new(
        vec![
            message(MessageRole::User, "Stream."),
            message(MessageRole::Agent, "One.\n\nTwo.\n\nThree"),
        ],
        Vec::new(),
    );
    let after = before.after(|snapshot| {
        Arc::make_mut(&mut snapshot.messages[1])
            .text
            .push_str(" more")
    });
    let (range, count) = changed(before.built(), after.built());
    assert_eq!(range, 3..4, "only the growing block is measured again");
    assert_eq!(count, 1);

    let longer = after.after(|snapshot| {
        Arc::make_mut(&mut snapshot.messages[1])
            .text
            .push_str("\n\nFour.")
    });
    let (range, count) = changed(after.built(), longer.built());
    assert_eq!(range, 4..4, "a new block is added under the unchanged ones");
    assert_eq!(count, 1);
}

#[test]
fn unit_a_finished_tool_call_changes_only_its_row() {
    let before = mixed();
    let after = before.after(|snapshot| {
        Arc::make_mut(&mut snapshot.tool_calls[1]).status = "completed".to_owned()
    });
    let (range, count) = changed(before.built(), after.built());
    assert_eq!(range, 5..6, "only the call's row");
    assert_eq!(count, 1);
}

#[test]
fn unit_reasoning_that_ends_changes_its_line() {
    let mut thinking = Conversation::new(
        vec![
            message(MessageRole::User, "Think."),
            message(MessageRole::Thought, "weighing it"),
        ],
        Vec::new(),
    );
    thinking.snapshot.status = AgentStatus::Working;
    let ended = thinking.after(|snapshot| snapshot.status = AgentStatus::Ready);
    let (range, count) = changed(thinking.built(), ended.built());
    assert_eq!(range, 1..2, "\"Thinking…\" becomes \"Thought\"");
    assert_eq!(count, 1);
}

#[test]
fn unit_a_new_message_adds_rows_without_touching_the_ones_above() {
    let before = mixed();
    let after = before.after(|snapshot| {
        snapshot
            .messages
            .push(message(MessageRole::User, "Thanks.").into());
    });
    let (range, count) = changed(before.built(), after.built());
    assert_eq!(range, 7..7);
    assert_eq!(count, 1);
}

fn read(id: &str, status: &str) -> ToolCall {
    ToolCall {
        kind: "read".to_owned(),
        ..call(id, 0, status)
    }
}

/// The call ranges of the conversation's tool rows.
fn tool_rows(calls: Vec<ToolCall>) -> Vec<std::ops::Range<usize>> {
    Conversation::new(Vec::new(), calls)
        .rows
        .into_iter()
        .filter_map(|row| match row {
            Row::Tools { calls, .. } => Some(calls),
            _ => None,
        })
        .collect()
}

#[test]
fn unit_finished_reads_in_a_row_share_one_row() {
    let calls = vec![
        read("a", "completed"),
        read("b", "completed"),
        call("run", 0, "completed"),
        read("c", "completed"),
    ];
    assert_eq!(tool_rows(calls), [0..2, 2..3, 3..4]);
}

#[test]
fn unit_a_read_still_running_or_failed_has_a_row_of_its_own() {
    let calls = vec![
        read("a", "completed"),
        read("b", "in_progress"),
        read("c", "failed"),
        read("d", "completed"),
    ];
    assert_eq!(tool_rows(calls), [0..1, 1..2, 2..3, 3..4]);
}

#[test]
fn unit_a_switch_is_a_row_of_its_own_where_it_happened() {
    let conversation = Conversation::new(
        vec![
            message(MessageRole::User, "Fix it"),
            message(MessageRole::Switch, "Switched to GPT-5 · ChatGPT"),
            message(MessageRole::User, "Go on"),
        ],
        Vec::new(),
    );
    assert_eq!(
        conversation.rows,
        vec![Row::User(0), Row::Switch(1), Row::User(2)]
    );
    let same = conversation.after(|_| {});
    let (range, count) = changed(conversation.built(), same.built());
    assert_eq!(
        (range.len(), count),
        (0, 0),
        "an unchanged marker isn't measured again"
    );
}
