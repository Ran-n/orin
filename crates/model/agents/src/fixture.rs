/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/11 17:45:43.835809
+ Revised: 	2026/12/02 16:35:23.787102
*/

//! A deterministic offline ACP subprocess. Never invokes a model or vendor CLI.
//!
//! Built only with the `agent-fixture` feature: the agent tests and the desktop's rendered tests
//! each run it through a thin binary of their own package, since Cargo only hands a test the path
//! of its own package's binaries.

use serde_json::{Value, json};
use std::{
    env,
    fs::{self, OpenOptions},
    io::{self, BufRead, Write},
    path::PathBuf,
};

mod behavior;
mod edits;
mod handoff;
mod reopen;
mod session;
mod usage;

pub use reopen::REPLAYED;
pub use usage::{CONTEXT_SIZE, PER_TURN};

/// How many lines the `stream-lines` mode streams in one reply.
pub const STREAMED_LINES: usize = 2_000;
/// How long the `stream-paced` mode waits between its lines: 100 chunks a second, about twice the
/// rate of a fast real agent, so a CPU reading over the stream is what streaming costs and not how
/// quickly Orin catches up with a burst.
pub const STREAM_PACE: std::time::Duration = std::time::Duration::from_millis(10);
/// The paced stream's paragraphs: five lines each, as prose arrives.
const PARAGRAPH_LINES: usize = 5;

struct Fixture {
    mode: String,
    /// The engine the fixture speaks for (`ORIN_ACP_STAND_IN`), which names its models.
    engine: String,
    cwd: PathBuf,
    prompt: Option<Value>,
    authenticated: bool,
    unsupported: u8,
    /// Session options, like an adapter's model, effort, and mode pickers.
    model: String,
    effort: String,
    mode_choice: String,
    /// The last line of the conversation another engine handed over, when one was.
    handed: Option<String>,
    /// How many edit calls the fixture has made, which numbers the next one: each turn's edit is
    /// a call of its own, as a real agent's are.
    edits: usize,
    /// The context its turns have used, in tokens, which each answered turn reports.
    context_used: u64,
}
/// Speak ACP on stdin/stdout as the mode in `ORIN_ACP_FIXTURE_MODE` describes, until stdin ends.
pub fn run() -> anyhow::Result<()> {
    if env::args().any(|argument| argument == "--child") {
        return stay_as_child();
    }
    let mut fixture = Fixture::new()?;
    log_test_value()?;
    for line in io::stdin().lock().lines() {
        let line = line?;
        if let Some(path) = env::var_os("ORIN_ACP_FIXTURE_LOG") {
            writeln!(
                OpenOptions::new().create(true).append(true).open(path)?,
                "{line}"
            )?;
        }
        fixture.frame(serde_json::from_str(&line)?)?;
    }
    Ok(())
}

/// Write `ORIN_TEST_VALUE` into the log when both are set, so a test sees the environment the
/// fixture was started with.
fn log_test_value() -> anyhow::Result<()> {
    if let (Some(path), Ok(value)) = (
        env::var_os("ORIN_ACP_FIXTURE_LOG"),
        env::var("ORIN_TEST_VALUE"),
    ) {
        let line = serde_json::json!({ "orin_test_value": value });
        writeln!(
            OpenOptions::new().create(true).append(true).open(path)?,
            "{line}"
        )?;
    }
    Ok(())
}

/// The descendant the "child" mode starts: it reports its pid and runs until it is killed.
fn stay_as_child() -> anyhow::Result<()> {
    fs::write(
        env::var_os("ORIN_ACP_FIXTURE_CHILD_PID")
            .ok_or_else(|| anyhow::anyhow!("No child pid path"))?,
        std::process::id().to_string(),
    )?;
    loop {
        std::thread::sleep(std::time::Duration::from_secs(1));
    }
}

impl Fixture {
    fn new() -> anyhow::Result<Self> {
        let mode = env::var("ORIN_ACP_FIXTURE_MODE").unwrap_or_else(|_| "permission".into());
        let engine = env::var(crate::STAND_IN_ENV).unwrap_or_else(|_| "claude".into());
        Ok(Self {
            model: session::first_model(&engine).into(),
            engine,
            cwd: env::current_dir()?,
            prompt: None,
            // "expired" starts signed in and loses it once, at its first message.
            authenticated: mode == "expired",
            mode,
            unsupported: 0,
            effort: "low".into(),
            mode_choice: "ask".into(),
            handed: None,
            edits: 0,
            context_used: 0,
        })
    }
    fn frame(&mut self, frame: Value) -> anyhow::Result<()> {
        match frame["method"].as_str() {
            Some("initialize") => self.initialize(frame["id"].clone())?,
            Some("session/new") => self.new_session(frame["id"].clone())?,
            Some("session/load") => self.load_session(&frame)?,
            Some("session/resume") => self.resume_session(&frame)?,
            Some("authenticate") => self.authenticate(frame["id"].clone())?,
            Some("session/prompt") => self.prompt(frame)?,
            Some("session/set_config_option") => self.set_config_option(frame)?,
            Some("session/set_model") => self.set_model(frame)?,
            Some("session/cancel") => self.cancel()?,
            None => self.response(frame)?,
            _ => {}
        }
        Ok(())
    }

    fn authenticate(&mut self, id: Value) -> anyhow::Result<()> {
        self.authenticated = true;
        reply(id, json!({}))
    }

    fn set_model(&mut self, frame: Value) -> anyhow::Result<()> {
        self.model = frame["params"]["modelId"]
            .as_str()
            .unwrap_or_default()
            .into();
        reply(frame["id"].clone(), json!({}))
    }

    /// Cancelling answers the turn at once, late for "slow-cancel", and never for "ignore-cancel".
    fn cancel(&mut self) -> anyhow::Result<()> {
        match self.mode.as_str() {
            "slow-cancel" => {
                // Longer than Orin's old 5 s cancel deadline, well inside its grace period.
                std::thread::sleep(std::time::Duration::from_secs(7));
                self.complete("cancelled")
            }
            "ignore-cancel" => Ok(()),
            _ => self.complete("cancelled"),
        }
    }

    /// An answer from the client to a request the fixture made, identified by its id.
    fn response(&mut self, frame: Value) -> anyhow::Result<()> {
        if frame["id"] == "permission-1" {
            return self.permission_response(frame);
        }
        if frame["id"] == "fs-request" || frame["id"] == "terminal-request" {
            return self.refused_capability(frame);
        }
        Ok(())
    }

    /// The client must refuse each capability it did not advertise; the second refusal ends the turn.
    fn refused_capability(&mut self, frame: Value) -> anyhow::Result<()> {
        anyhow::ensure!(
            frame["error"]["code"] == -32601,
            "Client granted an unadvertised capability"
        );
        self.unsupported += 1;
        if self.unsupported == 2 {
            self.complete("end_turn")?;
        }
        Ok(())
    }

    /// The edit it asks to make: the whole file, before and after, as a real agent reports a
    /// rewrite; the text before is empty when the file isn't there yet.
    fn tool(&mut self) -> Value {
        let path = self.main_path();
        let old_text = std::fs::read_to_string(&path).unwrap_or_default();
        let id = self.next_edit();
        json!({"sessionUpdate":"tool_call","toolCallId":id,"title":"Update src/main.rs","kind":"edit","status":"pending",
            "locations":[{"path":path}],"content":[{"type":"diff","path":path,"oldText":old_text,"newText":new_text()}]})
    }

    /// End the turn; an answered one first reports the context it used, as real adapters do.
    fn complete(&mut self, reason: &str) -> anyhow::Result<()> {
        if reason == "end_turn" && self.prompt.is_some() {
            self.grow_context()?;
        }
        self.finish(reason)
    }

    /// Answer the open prompt with `reason`, and nothing else.
    fn finish(&mut self, reason: &str) -> anyhow::Result<()> {
        if let Some(id) = self.prompt.take() {
            reply(id, json!({"stopReason":reason}))?;
        }
        Ok(())
    }
}

fn new_text() -> &'static str {
    "fn main() {\n    println!(\"Created with Orin\");\n}\n"
}
fn reply(id: Value, result: Value) -> anyhow::Result<()> {
    emit(json!({"jsonrpc":"2.0","id":id,"result":result}))
}
fn update(update: Value) -> anyhow::Result<()> {
    emit(
        json!({"jsonrpc":"2.0","method":"session/update","params":{"sessionId":"fixture-session","update":update}}),
    )
}
fn emit(frame: Value) -> anyhow::Result<()> {
    serde_json::to_writer(io::stdout().lock(), &frame)?;
    io::stdout().write_all(b"\n")?;
    io::stdout().flush()?;
    Ok(())
}
