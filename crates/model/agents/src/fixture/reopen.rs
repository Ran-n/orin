/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 08:49:27.493982
+ Revised: 	2026/12/02 16:35:23.908159
*/

//! Opening an earlier session again, as adapters do: the fixture announces `loadSession` and
//! `sessionCapabilities.resume` (mode `no-load` neither, mode `resume-only` the resume alone). It
//! knows one session, `fixture-session`: a load replays two exchanges of it before answering, a
//! resume answers at once, and any other id is refused with "not found" (`-32002`).

use super::{Fixture, emit, reply, update};
use serde_json::{Value, json};

/// The only session the fixture can open again.
const KNOWN: &str = "fixture-session";
/// What a load replays: the user's messages and the agent's replies, in order.
pub const REPLAYED: [(&str, &str); 2] = [
    ("Earlier question one", "Earlier answer one."),
    ("Earlier question two", "Earlier answer two."),
];

impl Fixture {
    /// The capabilities `initialize` announces.
    pub(super) fn capabilities(&self) -> Value {
        let mut capabilities = json!({"promptCapabilities":{
            "image":self.mode != "no-images","embeddedContext":self.mode != "no-embedded"}});
        if self.mode != "no-load" {
            capabilities["sessionCapabilities"] = json!({"resume":{}});
        }
        if !matches!(self.mode.as_str(), "no-load" | "resume-only") {
            capabilities["loadSession"] = json!(true);
        }
        capabilities
    }

    pub(super) fn load_session(&self, frame: &Value) -> anyhow::Result<()> {
        if !known(frame) {
            return not_found(frame);
        }
        for (asked, answered) in REPLAYED {
            update(
                json!({"sessionUpdate":"user_message_chunk","content":{"type":"text","text":asked}}),
            )?;
            update(super::behavior::message_chunk(answered))?;
        }
        self.opened_again(frame)
    }

    pub(super) fn resume_session(&self, frame: &Value) -> anyhow::Result<()> {
        if !known(frame) {
            return not_found(frame);
        }
        self.opened_again(frame)
    }

    /// The answer to a load or resume: the session's options, then its commands.
    fn opened_again(&self, frame: &Value) -> anyhow::Result<()> {
        reply(
            frame["id"].clone(),
            json!({"configOptions":self.config_options()}),
        )?;
        self.offer_commands()
    }
}

fn known(frame: &Value) -> bool {
    frame["params"]["sessionId"] == KNOWN
}

fn not_found(frame: &Value) -> anyhow::Result<()> {
    emit(
        json!({"jsonrpc":"2.0","id":frame["id"],"error":{"code":-32002,"message":"Session not found"}}),
    )
}
