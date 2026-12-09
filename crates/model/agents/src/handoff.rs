/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/01 03:18:51.901580
+ Revised: 	2026/12/02 16:35:23.998376
*/

//! The handoff: the conversation so far, as plain text, for an engine that carries on a
//! conversation another engine started. Each user message, each reply's text, and one line per
//! tool call, oldest first; images go as their file paths. When it is too long for the new
//! model, the oldest entries go first, never the latest user message.
//!
//! Doesn't own: starting the new engine or sending it this text (`engine_switch.rs`).

#[cfg(test)]
mod tests;

use crate::{AgentMessage, AgentSnapshot, MessageRole, ToolCall};

/// What the new engine reads before the conversation.
pub const PREFACE: &str = "You are continuing a conversation another assistant started in this project. \
Here is the conversation so far; the files already reflect its changes. Read it as context only: \
reply with a short acknowledgement and don't use any tools now. The user's next message follows \
separately.";
/// The budget, in characters, when the new model's context window isn't known.
pub const UNKNOWN_WINDOW_BUDGET: usize = 100_000;
/// The share of the context window the handoff may take, in percent.
const WINDOW_SHARE: u64 = 60;
/// Characters per token, roughly, for English text and code.
const CHARS_PER_TOKEN: u64 = 4;

/// How many characters the handoff may take in a context window of `tokens` (as the engine's usage
/// report gives it): 60 % of it, or [`UNKNOWN_WINDOW_BUDGET`] when it isn't known.
pub fn budget(tokens: Option<u64>) -> usize {
    tokens
        .filter(|tokens| *tokens > 0)
        .map_or(UNKNOWN_WINDOW_BUDGET, |tokens| {
            let chars = tokens.saturating_mul(CHARS_PER_TOKEN) * WINDOW_SHARE / 100;
            usize::try_from(chars).unwrap_or(usize::MAX)
        })
}

/// The handoff text for `conversation`, within `budget` characters when the latest user message
/// allows it.
pub fn handoff_text(conversation: &AgentSnapshot, budget: usize) -> String {
    let entries = entries(conversation);
    let dropped = dropped_count(&entries, budget);
    let mut text = PREFACE.to_owned();
    if dropped > 0 {
        text.push_str(&format!("\n\n({dropped} earlier messages left out)"));
    }
    for entry in &entries[dropped..] {
        text.push_str("\n\n");
        text.push_str(&entry.text);
    }
    text
}

/// One part of the conversation as the handoff writes it.
struct Entry {
    text: String,
    /// The user wrote it.
    from_user: bool,
}

/// The conversation's messages and tool calls in the order they happened; reasoning and Orin's own
/// notes are left out.
fn entries(conversation: &AgentSnapshot) -> Vec<Entry> {
    let (messages, calls) = (&conversation.messages, &conversation.tool_calls);
    let mut entries = Vec::new();
    let mut next_call = 0;
    for index in 0..=messages.len() {
        let last = index == messages.len();
        while next_call < calls.len() && (last || calls[next_call].after_message <= index) {
            entries.push(Entry {
                text: tool_line(&calls[next_call]),
                from_user: false,
            });
            next_call += 1;
        }
        entries.extend(
            messages
                .get(index)
                .and_then(|message| message_entry(message)),
        );
    }
    entries
}

fn message_entry(message: &AgentMessage) -> Option<Entry> {
    let text = match message.role {
        MessageRole::User => user_text(message),
        MessageRole::Agent => format!("Assistant: {}", message.text),
        MessageRole::Thought | MessageRole::Notice | MessageRole::Switch => return None,
    };
    Some(Entry {
        text,
        from_user: message.role == MessageRole::User,
    })
}

/// "User: …", then a line per image with the file it waits in (its name while still in memory).
fn user_text(message: &AgentMessage) -> String {
    let mut text = format!("User: {}", message.text);
    for image in &message.attachments {
        let path = image.stored.as_ref().map(|path| path.display().to_string());
        text.push_str(&format!(
            "\n(Image: {})",
            path.unwrap_or(image.name.clone())
        ));
    }
    text
}

/// "Edited src/main.rs", "Ran cargo test": what the call did, in a line.
fn tool_line(call: &ToolCall) -> String {
    let target = || paths(call).unwrap_or_else(|| call.title.clone());
    match call.kind.as_str() {
        "edit" => format!("Edited {}", target()),
        "delete" => format!("Deleted {}", target()),
        "move" => format!("Moved {}", target()),
        "read" => format!("Read {}", target()),
        "execute" => format!("Ran {}", command(call)),
        "search" => format!("Searched: {}", call.title),
        "fetch" => format!("Fetched {}", call.title),
        _ => format!("Used a tool: {}", call.title),
    }
}

/// The files the call names, comma separated; `None` when it names none.
fn paths(call: &ToolCall) -> Option<String> {
    let mut shown: Vec<String> = Vec::new();
    for path in call.locations.iter().chain(&call.diff_paths) {
        let path = path.display().to_string();
        if !shown.contains(&path) {
            shown.push(path);
        }
    }
    (!shown.is_empty()).then(|| shown.join(", "))
}

/// The command the call ran, as the agent reported it; its title when it named none.
fn command(call: &ToolCall) -> String {
    let input = call.raw_input.as_ref();
    let command = input.and_then(|input| input.get("command"));
    match command {
        Some(serde_json::Value::String(text)) => text.clone(),
        Some(serde_json::Value::Array(parts)) => {
            let words: Vec<&str> = parts.iter().filter_map(|part| part.as_str()).collect();
            words.join(" ")
        }
        _ => call.title.clone(),
    }
}

/// How many entries, oldest first, are left out so the text fits `budget`: never the latest user
/// message or anything after it.
fn dropped_count(entries: &[Entry], budget: usize) -> usize {
    let keep_from = entries.iter().rposition(|entry| entry.from_user);
    let limit = keep_from.unwrap_or(entries.len());
    let mut total = PREFACE.len()
        + entries
            .iter()
            .map(|entry| entry.text.len() + 2)
            .sum::<usize>();
    let mut dropped = 0;
    while total > budget && dropped < limit {
        total -= entries[dropped].text.len() + 2;
        dropped += 1;
    }
    dropped
}
