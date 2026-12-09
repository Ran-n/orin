/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/11 18:02:55.287476
+ Revised: 	2026/12/02 16:35:23.818032
*/

//! What the fixture does with a message, by the mode it runs in or the words of the message.

use super::*;

/// One byte more than the client reads, counting the line's end.
const OVERSIZED: usize = crate::protocol::MAX_FRAME_BYTES + 1;
/// Past everything the client keeps of one tool call, and, sent twice, past its old message limit.
const SCREENSHOT_BYTES: usize = 3 * 1_024 * 1_024;

impl Fixture {
    pub(super) fn prompt(&mut self, frame: Value) -> anyhow::Result<()> {
        self.prompt = Some(frame["id"].clone());
        match self.mode.as_str() {
            "prompt-error" => return self.fail_prompt(),
            "expired" if self.authenticated => return self.lose_sign_in(),
            "crash" => std::process::exit(17),
            "oversized" => return write_oversized_frame(),
            "stream-lines" => return self.stream_lines(None),
            "stream-paced" => return self.stream_lines(Some(STREAM_PACE)),
            _ => {}
        }
        if let Some(seen) = images_seen(&frame) {
            update(message_chunk(&seen))?;
            return self.complete("end_turn");
        }
        let text = frame["params"]["prompt"][0]["text"].as_str();
        if let Some(handoff) = text.filter(|text| text.starts_with(crate::handoff::PREFACE)) {
            return self.take_handoff(handoff);
        }
        if let Some(percent) = text.and_then(usage::filled_to) {
            return self.fill_context(percent);
        }
        if let Some(command) = text.filter(|text| text.starts_with('/')) {
            update(message_chunk(&format!("Ran {command}")))?;
            return self.complete("end_turn");
        }
        match text {
            Some("plan first") => self.plan_first(),
            Some("take a screenshot") => self.screenshot(),
            Some("leave a call open") => self.leave_call_open(),
            Some("go deep") => self.go_deep(),
            Some("Report your progress.") => self.report(),
            Some("hold") => update(message_chunk("Waiting for cancellation.")),
            Some("what came before") => self.tell_what_came_before(),
            Some("edit twice") => self.edit_twice(),
            _ => self.answer_change_request(),
        }
    }

    /// The turn errors out after writing to stderr, whose text must never reach the log.
    pub(super) fn fail_prompt(&mut self) -> anyhow::Result<()> {
        io::stderr().write_all(b"ACP_STDERR_SECRET_MUST_NOT_BE_LOGGED\n")?;
        emit(
            json!({"jsonrpc":"2.0","id":self.prompt.take(),"error":{"code":-32603,"message":"ACP_ERROR_SECRET_MUST_NOT_BE_LOGGED"}}),
        )
    }

    /// The sign-in ends in the middle of the conversation, with a call still open.
    fn lose_sign_in(&mut self) -> anyhow::Result<()> {
        self.authenticated = false;
        update(self.tool())?;
        emit(
            json!({"jsonrpc":"2.0","id":self.prompt.take(),"error":{"code":-32000,"message":"Authentication required"}}),
        )
    }

    /// A result sent twice in one message, as text to show and as raw output, 6 MiB in all.
    fn screenshot(&mut self) -> anyhow::Result<()> {
        let image = "x".repeat(SCREENSHOT_BYTES);
        update(
            json!({"sessionUpdate":"tool_call","toolCallId":"shot-1","title":"Take a screenshot","kind":"other","status":"completed",
            "content":[{"type":"content","content":{"type":"text","text":image}}],"rawOutput":image}),
        )?;
        self.complete("end_turn")
    }

    /// The turn ends with a call that never got a result.
    fn leave_call_open(&mut self) -> anyhow::Result<()> {
        update(self.tool())?;
        self.complete("end_turn")
    }

    /// The agent switches its own mode, as adapters do when asked to plan.
    fn plan_first(&mut self) -> anyhow::Result<()> {
        self.mode_choice = "plan".into();
        update(json!({"sessionUpdate":"current_mode_update","currentModeId":"plan"}))?;
        self.complete("end_turn")
    }

    /// The agent switches to its slower model, which the options then show.
    fn go_deep(&mut self) -> anyhow::Result<()> {
        self.model = "fixture-deep".into();
        update(
            json!({"sessionUpdate":"config_option_update","configOptions":self.config_options()}),
        )?;
        self.complete("end_turn")
    }

    /// The default turn: a thought and a message, then a refusal test, a plain end, or an edit.
    fn answer_change_request(&mut self) -> anyhow::Result<()> {
        update(thought_chunk("Reviewing the requested change."))?;
        update(message_chunk("I can update src/main.rs."))?;
        if self.mode == "unsupported" {
            return request_unadvertised();
        }
        if matches!(
            self.mode.as_str(),
            "normal" | "child" | "no-embedded" | "no-usage"
        ) {
            return self.complete("end_turn");
        }
        // Read first, as a real agent does, so the change turn's tool calls are a run of two.
        self.request_edit()
    }

    /// The read, the edit's tool call, then the permission request for the edit.
    fn request_edit(&mut self) -> anyhow::Result<()> {
        update(self.read_call("look-1"))?;
        update(self.tool())?;
        let mut request = edit_permission_request(&self.edit_id());
        if self.mode == "bad-permission" {
            request["params"]["options"][1]["optionId"] = json!("allow-once");
        }
        emit(request)
    }

    /// A turn as real adapters stream it: a plan, some text, a tool call, a malformed update
    /// (which must be skipped), then a Markdown reply and the plan again with more done.
    fn report(&mut self) -> anyhow::Result<()> {
        update(plan_update("in_progress", "pending"))?;
        update(message_chunk("Reading the entry point."))?;
        update(self.read_call("read-1"))?;
        update(json!({"sessionUpdate":"tool_call_update","status":"completed"}))?;
        update(message_chunk(REPORT))?;
        update(plan_update("completed", "in_progress"))?;
        self.complete("end_turn")
    }

    /// A long reply streamed one line per frame, as a chatty adapter sends it: `STREAMED_LINES`
    /// lines, one chunk each, at once or `pace` apart. Paced, it reads like a real reply, in
    /// paragraphs of `PARAGRAPH_LINES` lines, and the streaming budget measures Orin
    /// while it runs; at once, it is one paragraph, as the line-count test expects.
    fn stream_lines(&mut self, pace: Option<std::time::Duration>) -> anyhow::Result<()> {
        for line in 1..=STREAMED_LINES {
            let ends_paragraph = pace.is_some() && line % PARAGRAPH_LINES == 0;
            let gap = if ends_paragraph { "\n" } else { "" };
            update(message_chunk(&format!("line {line}\n{gap}")))?;
            if let Some(pace) = pace {
                std::thread::sleep(pace);
            }
        }
        self.complete("end_turn")
    }

    /// The edited file's path as the client sees it, under the session's working directory.
    pub(super) fn main_path(&self) -> String {
        self.cwd.join("src/main.rs").to_string_lossy().into_owned()
    }

    /// A completed read of the edited file, reported as a tool call with the given id.
    pub(super) fn read_call(&self, call_id: &str) -> Value {
        json!({"sessionUpdate":"tool_call","toolCallId":call_id,"title":"Read src/main.rs","kind":"read","status":"completed","locations":[{"path":self.main_path()}]})
    }

    pub(super) fn permission_response(&mut self, frame: Value) -> anyhow::Result<()> {
        if frame["result"]["outcome"]["outcome"] == "cancelled" {
            return self.complete("cancelled");
        }
        let allowed = frame["result"]["outcome"]["optionId"] == "allow-once";
        if allowed {
            fs::create_dir_all(self.cwd.join("src"))?;
            fs::write(self.cwd.join("src/main.rs"), new_text())?;
        }
        update(
            json!({"sessionUpdate":"tool_call_update","toolCallId":self.edit_id(),"status":if allowed {"completed"} else {"failed"}}),
        )?;
        update(
            json!({"sessionUpdate":"agent_message_chunk","content":{"type":"text","text":if allowed {"Updated src/main.rs."} else {"Change rejected."}}}),
        )?;
        self.complete("end_turn")
    }
}

/// The client must refuse each capability it did not advertise: these two requests are the test.
fn request_unadvertised() -> anyhow::Result<()> {
    emit(
        json!({"jsonrpc":"2.0","id":"fs-request","method":"fs/read_text_file","params":{"sessionId":"fixture-session","path":"outside"}}),
    )?;
    emit(
        json!({"jsonrpc":"2.0","id":"terminal-request","method":"terminal/create","params":{"sessionId":"fixture-session","command":"must-not-run"}}),
    )
}

/// A single frame past the client's limit, which the client must refuse.
fn write_oversized_frame() -> anyhow::Result<()> {
    io::stdout().write_all(&vec![b'x'; OVERSIZED])?;
    io::stdout().write_all(b"\n")?;
    io::stdout().flush()?;
    Ok(())
}

/// The client's permission request for the edit, offering an allow and a reject.
pub(super) fn edit_permission_request(id: &str) -> Value {
    json!({"jsonrpc":"2.0","id":"permission-1","method":"session/request_permission",
        "params":{"sessionId":"fixture-session","toolCall":{"toolCallId":id,"title":"Update src/main.rs","kind":"edit"},
        "options":[{"optionId":"allow-once","name":"Allow once","kind":"allow_once"},
        {"optionId":"reject-once","name":"Reject","kind":"reject_once"}]}})
}

/// The plan as the fixture reports it, with the statuses of the reading and the edit.
fn plan_update(first: &str, second: &str) -> Value {
    json!({"sessionUpdate":"plan","entries":[
        {"content":"Read the entry point","status":first},
        {"content":"Update the greeting","status":second},
        {"content":"Run the tests","status":"pending"}]})
}

/// "Saw 2 images: image/png, image/jpeg." for a message with images, so tests can check what
/// arrived; `None` for a message without any.
fn images_seen(frame: &Value) -> Option<String> {
    let blocks = frame["params"]["prompt"].as_array()?;
    let types: Vec<&str> = blocks
        .iter()
        .filter(|block| {
            block["type"] == "image" && block["data"].as_str().is_some_and(|data| !data.is_empty())
        })
        .filter_map(|block| block["mimeType"].as_str())
        .collect();
    (!types.is_empty()).then(|| format!("Saw {} images: {}.", types.len(), types.join(", ")))
}

pub(super) fn message_chunk(text: &str) -> Value {
    json!({"sessionUpdate":"agent_message_chunk","content":{"type":"text","text":text}})
}

pub(super) fn thought_chunk(text: &str) -> Value {
    json!({"sessionUpdate":"agent_thought_chunk","content":{"type":"text","text":text}})
}

/// The Markdown reply of the progress report.
const REPORT: &str = "## Summary\n\nThe entry point prints **one** greeting from `main`.\n\n- It builds with `cargo build`\n- Details are in [the readme](README.md)\n\n```rust\nfn main() {\n    println!(\"after\");\n}\n```\n";
