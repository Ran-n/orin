// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 12:25:38.454987
//+ Revised: 	2026/11/25 19:50:52.629022
// -----------------------------------------------------------------------------

//! Tool calls as the agent reports them: what ran, on which files, and with what output. Long
//! output is cut as it arrives, so one large result can't end the conversation.

use super::{Malformed, content_text};
use crate::{
    AgentSnapshot, ToolCall,
    limits::{
        CUT_MARK, MAX_OUTPUT_BYTES, MAX_PATH_BYTES, id_fits, is_oversized, label, shorten,
        shorten_value,
    },
    state::{LimitReached, MAX_TOOLS},
    tool_status::{COMPLETED, PENDING},
};
use anyhow::{Result, ensure};
use serde_json::Value;
use std::{
    collections::HashSet,
    path::{Path, PathBuf},
};

/// The most files one tool call is recorded as touching. Each new path is compared with the
/// ones already kept, so an unbounded list would cost quadratic time under the state lock.
pub(crate) const MAX_TOOL_PATHS: usize = 256;
/// The most changed files a session lists; an agent that rewrites more is reviewed with Git.
pub(crate) const MAX_CHANGED_FILES: usize = 2_000;
/// The kinds of call that change files in the project.
const CHANGING_KINDS: [&str; 3] = ["edit", "delete", "move"];

pub(crate) fn tool_update(state: &mut AgentSnapshot, update: &Value) -> Result<()> {
    let id = update["toolCallId"]
        .as_str()
        .ok_or(Malformed("Agent tool call has no id."))?;
    if !id_fits(id) {
        return Err(Malformed("Agent tool call has an overlong id.").into());
    }
    let index = tool_index(state, id)?;
    let tool = &mut state.tool_calls[index];
    describe(tool, update);
    if let Some(contents) = update["content"].as_array() {
        set_content(tool, contents);
    }
    set_raw(tool, update);
    state.stop_leftover(index);
    record_changes(state, index);
    state.ensure_text_fits("")
}

/// Where the call with `id` is kept, adding it when this is its first update.
fn tool_index(state: &mut AgentSnapshot, id: &str) -> Result<usize> {
    if let Some(index) = state.tool_calls.iter().position(|call| call.id == id) {
        return Ok(index);
    }
    ensure!(
        state.tool_calls.len() < MAX_TOOLS,
        LimitReached("Session reached its tool call limit".into())
    );
    state.finish_thought();
    state.tool_calls.push(ToolCall {
        id: id.into(),
        title: id.into(),
        kind: "other".into(),
        status: PENDING.into(),
        after_message: state.messages.len(),
        ..ToolCall::default()
    });
    Ok(state.tool_calls.len() - 1)
}

/// Take the fields the update carries; the ones it leaves out keep their value.
fn describe(tool: &mut ToolCall, update: &Value) {
    replace(&mut tool.title, &update["title"]);
    replace(&mut tool.kind, &update["kind"]);
    replace(&mut tool.status, &update["status"]);
    if let Some(locations) = update["locations"].as_array() {
        tool.locations = paths(locations);
    }
}

/// Take the raw input and output the update carries. Adapters send a result twice, as the text to
/// show and as raw output; the raw one is kept only when there is no text.
fn set_raw(tool: &mut ToolCall, update: &Value) {
    if let Some(value) = update.get("rawInput") {
        tool.raw_input = present(tool, value);
    }
    if tool.content_has_text {
        tool.raw_output = None;
    } else if let Some(value) = update.get("rawOutput") {
        tool.raw_output = present(tool, value);
    }
    tool.measure_raw();
}

fn replace(target: &mut String, source: &Value) {
    if let Some(text) = source.as_str() {
        *target = label(text);
    }
}

/// An explicit `null` clears the value; a long one is cut.
fn present(tool: &mut ToolCall, value: &Value) -> Option<Value> {
    if is_oversized(value) {
        note_shortened(tool);
    }
    (!value.is_null()).then(|| shorten_value(value))
}

/// Logged once per call: a call that streams its output is cut again on every update.
fn note_shortened(tool: &mut ToolCall) {
    if !tool.shortened {
        tool.shortened = true;
        tracing::info!(
            target: "orin::agents",
            limit = MAX_OUTPUT_BYTES,
            "long tool call input or output shortened"
        );
    }
}

fn paths(locations: &[Value]) -> Vec<PathBuf> {
    locations
        .iter()
        .filter_map(named_path)
        .take(MAX_TOOL_PATHS)
        .collect()
}

/// The `path` an entry names, unless it is longer than a path can be.
fn named_path(entry: &Value) -> Option<PathBuf> {
    entry["path"]
        .as_str()
        .filter(|path| path.len() <= MAX_PATH_BYTES)
        .map(PathBuf::from)
}

fn set_content(tool: &mut ToolCall, contents: &[Value]) {
    tool.content = kept_content(contents);
    let last = tool.content.last();
    if last.is_some_and(|text| text.ends_with(CUT_MARK)) {
        note_shortened(tool);
    }
    tool.content_has_text = contents.iter().any(is_text);
    tool.diff_paths.clear();
    remember_diffs(&mut tool.diff_paths, contents);
}

/// The contents as text, in order, until they reach what one call keeps.
fn kept_content(contents: &[Value]) -> Vec<String> {
    let mut kept = Vec::new();
    let mut left = MAX_OUTPUT_BYTES;
    for content in contents {
        let text = tool_content(content);
        kept.push(shorten(&text, left));
        // Past the limit even by one byte, the entry just kept ends with the mark.
        if text.len() > left {
            break;
        }
        left -= text.len();
    }
    kept
}

/// Whether `content` is text to read, rather than a diff, a terminal's id, or a placeholder.
fn is_text(content: &Value) -> bool {
    content["type"] == "content"
        && content["content"]["text"]
            .as_str()
            .is_some_and(|text| !text.trim().is_empty())
}

/// A finished call that changes files adds them to the session's changed files.
fn record_changes(state: &mut AgentSnapshot, index: usize) {
    let tool = &state.tool_calls[index];
    if tool.status != COMPLETED || !CHANGING_KINDS.contains(&tool.kind.as_str()) {
        return;
    }
    // Compared through a set: comparing each path with every known one would cost quadratic time
    // under the state lock.
    let mut known: HashSet<&Path> = state.changed_files.iter().map(PathBuf::as_path).collect();
    let mut new: Vec<PathBuf> = Vec::new();
    for path in tool.locations.iter().chain(&tool.diff_paths) {
        if known.insert(path) {
            new.push(path.clone());
        }
    }
    let room = MAX_CHANGED_FILES.saturating_sub(state.changed_files.len());
    if new.len() > room {
        tracing::warn!(target: "orin::agents", limit = MAX_CHANGED_FILES, "changed file list is full");
        new.truncate(room);
    }
    state.changed_files.append(&mut new);
}

fn tool_content(content: &Value) -> String {
    match content["type"].as_str() {
        Some("content") => content_text(&content["content"]),
        Some("diff") => format!(
            "{}\n---\n{}\n+++\n{}",
            content["path"].as_str().unwrap_or_default(),
            content["oldText"].as_str().unwrap_or_default(),
            content["newText"].as_str().unwrap_or_default()
        ),
        Some("terminal") => format!(
            "[Agent terminal: {}]",
            content["terminalId"].as_str().unwrap_or("unknown")
        ),
        _ => "[Unsupported tool content]".into(),
    }
}

fn remember_diffs(changed_files: &mut Vec<PathBuf>, contents: &[Value]) {
    for content in contents.iter().filter(|content| content["type"] == "diff") {
        if changed_files.len() >= MAX_TOOL_PATHS {
            break;
        }
        if let Some(path) = named_path(content).filter(|path| !changed_files.contains(path)) {
            changed_files.push(path);
        }
    }
}
