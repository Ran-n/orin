/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/11 17:35:21.490311
+ Revised: 	2026/12/02 16:35:24.502185
*/

//! The messages of ACP v1 as JSON-RPC 2.0: what Orin sends, and whether what it reads is one.
//!
//! Doesn't own: the pipes they travel on (`transport.rs`) or what they do (`engine.rs`).

use crate::{EmbeddedText, Prompt, ResourceLink, attachments};
use anyhow::{Result, bail, ensure};
use serde_json::{Value, json};

/// The longest message read. An adapter sends a file or a screenshot whole, sometimes twice in one
/// message; what is kept of it is cut later (`limits.rs`).
pub(super) const MAX_FRAME_BYTES: usize = 16 * 1_024 * 1_024;
/// The error code for a request that needs a sign-in first.
pub(super) const AUTH_REQUIRED: i64 = -32000;

pub(super) fn initialize() -> Value {
    request(
        1,
        "initialize",
        json!({"protocolVersion":1,"clientCapabilities":{},
        "clientInfo":{"name":"orin","title":"Orin","version":env!("CARGO_PKG_VERSION")}}),
    )
}

pub(super) fn new_session(cwd: &str, id: u64) -> Value {
    request(id, "session/new", json!({"cwd":cwd,"mcpServers":[]}))
}

/// Open an earlier session again, the agent replaying its conversation before it answers.
pub(super) fn load_session(cwd: &str, session: &str, id: u64) -> Value {
    request(
        id,
        "session/load",
        json!({"sessionId":session,"cwd":cwd,"mcpServers":[]}),
    )
}

/// Go on with an earlier session without its conversation being replayed.
pub(super) fn resume_session(cwd: &str, session: &str, id: u64) -> Value {
    request(
        id,
        "session/resume",
        json!({"sessionId":session,"cwd":cwd,"mcpServers":[]}),
    )
}

/// A message: its text, then one block per image, one link per file it mentions, then the
/// selected lines, embedded or quoted.
pub(super) fn prompt(id: u64, session: &str, prompt: &Prompt) -> Value {
    let mut blocks = vec![json!({"type":"text","text":prompt.text})];
    blocks.extend(prompt.images.iter().map(attachments::content_block));
    blocks.extend(prompt.links.iter().map(ResourceLink::content_block));
    blocks.extend(prompt.embedded.iter().map(EmbeddedText::content_block));
    blocks.extend(
        prompt
            .quoted
            .iter()
            .map(|text| json!({"type":"text","text":text})),
    );
    request(
        id,
        "session/prompt",
        json!({"sessionId":session,"prompt":blocks}),
    )
}

pub(super) fn request(id: u64, method: &str, params: Value) -> Value {
    json!({"jsonrpc":"2.0","id":id,"method":method,"params":params})
}

pub(super) fn notification(method: &str, params: Value) -> Value {
    json!({"jsonrpc":"2.0","method":method,"params":params})
}

pub(super) fn permission_response(id: Value, option: Option<&str>) -> Value {
    let outcome = option.map_or_else(
        || json!({"outcome":"cancelled"}),
        |option| json!({"outcome":"selected","optionId":option}),
    );
    json!({"jsonrpc":"2.0","id":id,"result":{"outcome":outcome}})
}

pub(super) fn method_error(id: Value, code: i64, message: &str) -> Value {
    json!({"jsonrpc":"2.0","id":id,"error":{"code":code,"message":message}})
}

pub(super) fn decode(bytes: &[u8]) -> Result<Value> {
    ensure!(
        bytes.len() <= MAX_FRAME_BYTES,
        "ACP message exceeds the {} MiB limit.",
        MAX_FRAME_BYTES >> 20
    );
    let frame: Value = serde_json::from_slice(bytes)?;
    ensure!(
        frame.is_object() && frame["jsonrpc"] == "2.0",
        "Agent sent an invalid JSON-RPC 2.0 message."
    );
    ensure_valid_id(&frame)?;
    ensure_message_kind(&frame)?;
    Ok(frame)
}

/// A message with a method is a request or notification with a string method; one without is a
/// response.
fn ensure_message_kind(frame: &Value) -> Result<()> {
    if frame.get("method").is_none() {
        return ensure_response_shape(frame);
    }
    ensure!(
        frame["method"].is_string(),
        "Agent sent an invalid method name."
    );
    Ok(())
}

/// A request id, when present, is a string or an integer.
fn ensure_valid_id(frame: &Value) -> Result<()> {
    if let Some(id) = frame.get("id") {
        ensure!(
            id.is_string() || id.is_u64() || id.is_i64(),
            "Agent sent an invalid request id."
        );
    }
    Ok(())
}

/// A message without a method is a response: it has an id and exactly one of `result` or `error`.
fn ensure_response_shape(frame: &Value) -> Result<()> {
    ensure!(
        frame.get("id").is_some() && (frame.get("result").is_some() ^ frame.get("error").is_some()),
        "Agent sent an invalid JSON-RPC response."
    );
    Ok(())
}

pub(super) fn response_result(frame: &Value) -> Result<&Value> {
    if let Some(error) = frame.get("error") {
        if error["code"].as_i64() == Some(AUTH_REQUIRED) {
            bail!(
                "Authentication required. Sign in using the agent's own CLI, then restart this session."
            );
        }
        // Error payloads are untrusted and may include credentials or implementation details.
        bail!(
            "This request is not available. Check the agent's sign-in and selected options, then try again."
        );
    }
    frame
        .get("result")
        .ok_or_else(|| anyhow::anyhow!("Agent response did not contain a result."))
}
