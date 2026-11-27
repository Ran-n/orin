// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 13:46:04.583046
//+ Revised: 	2026/11/24 07:46:59.981639
// -----------------------------------------------------------------------------

//! The fixture's session setup: the handshake, the session, and its option pickers.

use super::{Fixture, emit, reply};
use serde_json::{Value, json};
use std::{
    env,
    io::{self, Write},
    process::Command,
};

impl Fixture {
    pub(super) fn initialize(&mut self, id: Value) -> anyhow::Result<()> {
        if self.mode == "malformed" {
            io::stdout().write_all(b"{not json\n")?;
            io::stdout().flush()?;
            return Ok(());
        }
        if self.mode == "noisy" {
            // What a launcher or a careless adapter prints for people on the protocol's stream.
            io::stdout().write_all(b"\nnpm warn exec fetching the adapter\n[INFO] ready\r\n")?;
        }
        if self.mode == "child" {
            Command::new(env::current_exe()?)
                .arg("--child")
                .stdin(std::process::Stdio::null())
                .spawn()?;
        }
        reply(
            id,
            json!({"protocolVersion":if self.mode == "wrong-version" { 2 } else { 1 },
            "agentCapabilities":{},"agentInfo":{"name":"orin-fixture","version":"1"},
            "authMethods":[{"id":"fixture-login","name":"Fixture sign-in","description":"Offline fake authentication"}]}),
        )
    }

    pub(super) fn new_session(&self, id: Value) -> anyhow::Result<()> {
        if matches!(self.mode.as_str(), "auth" | "expired") && !self.authenticated {
            return emit(
                json!({"jsonrpc":"2.0","id":id,"error":{"code":-32000,"message":"Authentication required"}}),
            );
        }
        if self.mode == "legacy-models" {
            return reply(
                id,
                json!({"sessionId":"fixture-session","models":{"currentModelId":self.model,"availableModels":[
                    {"modelId":"fixture-fast","name":"Fixture Fast"},
                    {"modelId":"fixture-deep","name":"Fixture Deep"}]}}),
            );
        }
        reply(
            id,
            json!({"sessionId":"fixture-session","configOptions":self.config_options()}),
        )
    }

    /// Grouped model choices, an effort level, a mode, and an option of no shown category.
    pub(super) fn config_options(&self) -> Value {
        json!([
            {"id":"model","name":"Model","category":"model","type":"select","currentValue":self.model,"options":[
                {"group":"fixture","name":"Fixture","options":[
                    {"value":"fixture-fast","name":"Fixture Fast"},
                    {"value":"fixture-deep","name":"Fixture Deep","description":"Slower, more careful"},
                    {"value":"fixture-unavailable","name":"Unavailable model"}]}]},
            {"id":"effort","name":"Effort","category":"thought_level","type":"select","currentValue":self.effort,"options":[
                {"value":"low","name":"Low"},{"value":"high","name":"High"}]},
            {"id":"mode","name":"Mode","category":"mode","type":"select","currentValue":self.mode_choice,"options":[
                {"value":"ask","name":"Ask"},{"value":"code","name":"Code"},{"value":"plan","name":"Plan"}]},
            {"id":"fast","name":"Fast output","type":"boolean","currentValue":false}
        ])
    }

    pub(super) fn set_config_option(&mut self, frame: Value) -> anyhow::Result<()> {
        let value = frame["params"]["value"]
            .as_str()
            .unwrap_or_default()
            .to_owned();
        if value == "fixture-unavailable" {
            return emit(
                json!({"jsonrpc":"2.0","id":frame["id"],"error":{"code":-32602,"message":"That model is not available on this plan"}}),
            );
        }
        self.store_config(frame["params"]["configId"].as_str(), value);
        reply(
            frame["id"].clone(),
            json!({"configOptions":self.config_options()}),
        )
    }

    fn store_config(&mut self, config_id: Option<&str>, value: String) {
        match config_id {
            Some("model") => self.model = value,
            Some("effort") => self.effort = value,
            Some("mode") => self.mode_choice = value,
            _ => {}
        }
    }
}
