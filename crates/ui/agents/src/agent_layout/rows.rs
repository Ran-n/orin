/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/23 03:28:15.894145
+ Revised: 	2026/12/02 16:35:27.092329
*/

//! The conversation's rows, as its virtual list draws them: one per tool call (a run of files
//! read is one row, as the Claude Code extension for VS Code draws it), user message, reasoning
//! line and top-level block of each reply, then the changed files. Only the rows a new
//! snapshot changes are measured again, so a long reply streaming in costs what its last block
//! does, not what the whole conversation does.
//!
//! Doesn't own: drawing a row (`conversation.rs` and the files beside it) or the list's scroll
//! position (`agent_view.rs`).

mod days;
mod focus;
#[cfg(test)]
mod tests;

pub use days::{day_rows, local_date};
pub use focus::focus_rows;

use super::reasoning::{Thinking, thinking_in};
use orin_agents::{AgentSnapshot, MessageRole, ToolCall};
use orin_markdown::Parsed;
use std::{ops::Range, rc::Rc, sync::Arc};

/// One row of the conversation, by where its content lives in the snapshot.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Row {
    /// The note shown before anything has been said.
    Empty,
    /// The tool call in `calls`, or the run of finished reads there, made after message `after`.
    Tools {
        after: usize,
        calls: Range<usize>,
    },
    User(usize),
    Thought(usize),
    /// What Orin says about the session, between two messages.
    Notice(usize),
    /// Where the conversation moved to another engine.
    Switch(usize),
    /// Top-level block `block` of the agent's reply at `message`; block 0 carries the step's dot.
    Reply {
        message: usize,
        block: usize,
    },
    /// The files the agent changed, under everything else.
    Changed,
    /// In the focus view, the line standing for the steps of the turn the user message `turn`
    /// began (`focus::BEFORE_FIRST` before any): `count` calls, reasoning and notices.
    Steps {
        turn: usize,
        count: usize,
    },
    /// The line marking a new day, before the user message at this index.
    Day(usize),
}

impl Row {
    /// The message a row belongs to, so a view rebuilt in another shape finds its place again:
    /// a call's message is the one it follows, a steps line's the one that began its turn.
    pub fn message(&self) -> Option<usize> {
        match self {
            Self::User(index)
            | Self::Thought(index)
            | Self::Notice(index)
            | Self::Switch(index)
            | Self::Day(index) => Some(*index),
            Self::Reply { message, .. } => Some(*message),
            Self::Tools { after, .. } => Some(*after),
            Self::Steps { turn, .. } => Some(*turn),
            Self::Empty | Self::Changed => None,
        }
    }
}

/// The rows of one snapshot, with what they were built from.
#[derive(Clone, Copy)]
pub struct Built<'a> {
    pub rows: &'a [Row],
    pub snapshot: &'a AgentSnapshot,
    pub replies: &'a [Parsed],
}

/// The rows for `snapshot`, whose agent replies are parsed in `replies`: messages and tool calls in
/// the order they happened.
pub fn rows(snapshot: &AgentSnapshot, replies: &[Parsed]) -> Vec<Row> {
    let messages = &snapshot.messages;
    let calls = &snapshot.tool_calls;
    let mut rows = Vec::new();
    if messages.is_empty() && calls.is_empty() {
        rows.push(Row::Empty);
    }
    let mut next = 0;
    for index in 0..=messages.len() {
        let last = index == messages.len();
        let start = next;
        while next < calls.len() && (last || calls[next].after_message <= index) {
            next += 1;
        }
        rows.extend(call_rows(calls, start..next));
        if let Some(message) = messages.get(index) {
            push_message(&mut rows, index, message.role, replies);
        }
    }
    if !snapshot.changed_files.is_empty() {
        rows.push(Row::Changed);
    }
    rows
}

/// The rows of the calls in `range`: one each, except that two or more finished reads in a row
/// share one, "Read a.rs, b.rs".
fn call_rows(calls: &[Arc<ToolCall>], range: std::ops::Range<usize>) -> Vec<Row> {
    let mut rows = Vec::new();
    let mut start = range.start;
    while start < range.end {
        let reads = calls[start..range.end]
            .iter()
            .take_while(|call| is_finished_read(call))
            .count();
        let end = start + reads.max(1);
        rows.push(Row::Tools {
            after: calls[start].after_message,
            calls: start..end,
        });
        start = end;
    }
    rows
}

/// A read that ended well, which joins the reads beside it in one row.
pub fn is_finished_read(call: &ToolCall) -> bool {
    call.kind == "read" && call.status == "completed"
}

fn push_message(rows: &mut Vec<Row>, index: usize, role: MessageRole, replies: &[Parsed]) {
    match role {
        MessageRole::User => rows.push(Row::User(index)),
        MessageRole::Thought => rows.push(Row::Thought(index)),
        MessageRole::Notice => rows.push(Row::Notice(index)),
        MessageRole::Switch => rows.push(Row::Switch(index)),
        MessageRole::Agent => {
            // An empty reply still has its dot on the rail.
            let blocks = replies
                .get(index)
                .map_or(0, |reply| reply.blocks.len())
                .max(1);
            rows.extend((0..blocks).map(|block| Row::Reply {
                message: index,
                block,
            }));
        }
    }
}

/// The rows of `old` that `new` replaces, and how many rows take their place: everything between
/// the two lists' common start and common end. The list measures only those again.
pub fn changed(old: Built, new: Built) -> (Range<usize>, usize) {
    let shorter = old.rows.len().min(new.rows.len());
    let prefix = (0..shorter)
        .take_while(|&index| same_row(old, index, new, index))
        .count();
    let suffix = (0..shorter - prefix)
        .take_while(|&back| {
            same_row(
                old,
                old.rows.len() - 1 - back,
                new,
                new.rows.len() - 1 - back,
            )
        })
        .count();
    (
        prefix..old.rows.len() - suffix,
        new.rows.len() - prefix - suffix,
    )
}

/// Whether row `at_old` of `old` draws exactly as row `at_new` of `new`.
fn same_row(old: Built, at_old: usize, new: Built, at_new: usize) -> bool {
    let row = &new.rows[at_new];
    if old.rows[at_old] != *row {
        return false;
    }
    let (before, after) = (old.snapshot, new.snapshot);
    match row {
        Row::Empty => before.status == after.status,
        Row::Tools { calls, .. } => {
            before.tool_calls[calls.clone()] == after.tool_calls[calls.clone()]
                && before.pending_permissions == after.pending_permissions
        }
        Row::User(message) | Row::Notice(message) | Row::Switch(message) => {
            before.messages[*message] == after.messages[*message]
        }
        Row::Thought(message) => {
            before.messages[*message] == after.messages[*message]
                && thinking(before, *message) == thinking(after, *message)
        }
        Row::Reply { message, block } => same_block(old.replies, new.replies, *message, *block),
        // Cheap to measure, and drawn from state outside the snapshot too.
        Row::Changed | Row::Steps { .. } | Row::Day(_) => false,
    }
}

fn thinking(snapshot: &AgentSnapshot, message: usize) -> Thinking {
    thinking_in(snapshot, message, &snapshot.messages[message])
}

/// A reply block draws the same when it and the block above it (which sets its top margin) are
/// unchanged.
fn same_block(old: &[Parsed], new: &[Parsed], message: usize, block: usize) -> bool {
    let (Some(before), Some(after)) = (old.get(message), new.get(message)) else {
        return false;
    };
    let (before, after) = (&before.blocks, &after.blocks);
    if Rc::ptr_eq(before, after) {
        return true;
    }
    let above = block.checked_sub(1);
    before.get(block) == after.get(block)
        && above.map(|above| before.get(above)) == above.map(|above| after.get(above))
}
