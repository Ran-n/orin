/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/18 20:07:30.485085
+ Revised: 	2026/12/02 16:35:22.736318
*/

//! The agents and their conversation: starting a session, prompting, answering its permission
//! requests, and its option chips (model, effort, mode).

use anyhow::Result;
use serde_json::Value;

use crate::rendered::{
    agent_flow::{self, current, has},
    driver::AppDriver,
};

pub struct Agents<'a> {
    pub(super) app: &'a mut AppDriver,
}

impl Agents<'_> {
    /// The empty conversation's Orin button, waiting for the first session to be ready.
    pub fn start(&mut self) -> Result<Value> {
        self.app.click("start-orin")?;
        self.app
            .wait_for("session ready", |state| session_status(state, 0) == "Ready")
    }

    /// + New agent › Orin: a second session beside the first.
    pub fn start_another(&mut self) -> Result<()> {
        agent_flow::start_another(self.app)
    }

    /// Type `text` into the selected session's prompt and send it.
    pub fn prompt(&mut self, text: &str) -> Result<()> {
        agent_flow::prompt(self.app, text)
    }

    /// Wait for the first session to ask permission to change `src/main.rs`.
    pub fn wait_for_permission(&mut self) -> Result<Value> {
        agent_flow::wait_permission(self.app)
    }

    /// Allow the request on screen once.
    pub fn allow_once(&mut self) -> Result<()> {
        agent_flow::approve(self.app)
    }

    /// Start Claude and let it write `src/main.rs`: prompt it, and allow the change it asks for.
    pub fn let_claude_change_main(&mut self) -> Result<()> {
        self.start()?;
        self.prompt("Please update the main program.")?;
        self.wait_for_permission()?;
        self.allow_once()
    }

    /// Ask the running session to write `src/main.rs` again and allow it; returns once the file
    /// holds the agent's text.
    pub fn let_claude_change_main_again(&mut self) -> Result<()> {
        self.prompt("Please update the main program again.")?;
        self.wait_for_permission()?;
        self.allow_once()?;
        let main = self.app.fixture_file("src/main.rs");
        self.app.wait_for("the agent's text is on disk", |_| {
            std::fs::read_to_string(&main).is_ok_and(|text| text.contains("Created with Orin"))
        })?;
        Ok(())
    }

    /// Start Claude and have it make two changes to `src/main.rs` without asking, as an agent
    /// allowed to edit does; returns once both are on disk.
    pub fn make_two_changes(&mut self) -> Result<()> {
        self.start()?;
        self.prompt("edit twice")?;
        let main = self.app.fixture_file("src/main.rs");
        self.app.wait_for("both changes are on disk", |_| {
            std::fs::read_to_string(&main).is_ok_and(|text| text.contains("// second change"))
        })?;
        Ok(())
    }

    /// Open the session's chip for `option` (such as `model`), waiting for `entry` in its menu.
    pub fn open_option(&mut self, option: &str, entry: &str) -> Result<Value> {
        self.app.click(&format!("agent-option-chip-{option}"))?;
        let entry = format!("agent-option-{option}-{entry}");
        self.app.wait_for("option menu", |state| has(state, &entry))
    }

    /// Choose `model` from the model chip's menu (which lists `fixture-deep` when open).
    pub fn pick_model(&mut self, model: &str) -> Result<()> {
        self.open_option("model", "fixture-deep")?;
        self.app.click(&format!("agent-option-model-{model}"))
    }

    /// Choose `model`, waiting for the first session to use it with its menu closed.
    pub fn choose_model(&mut self, model: &str) -> Result<Value> {
        self.pick_model(model)?;
        let entry = format!("agent-option-model-{model}");
        self.app.wait_for("model changed", |state| {
            agent_flow::session(state).is_some_and(|agent| {
                current(agent, "model").as_deref() == Some(model) && agent["error"].is_null()
            }) && !has(state, &entry)
        })
    }
}

/// The status of session `index` (`Ready`, `WaitingPermission`, …), or "" when there is none.
pub fn session_status(state: &Value, index: usize) -> &str {
    state["agent_sessions"][index]["status"]
        .as_str()
        .unwrap_or_default()
}

/// The model session `index` uses.
pub fn session_model(state: &Value, index: usize) -> Option<String> {
    current(&state["agent_sessions"][index], "model")
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn each_session_reports_its_own_status() {
        let state =
            json!({"agent_sessions": [{"status": "Ready"}, {"status": "WaitingPermission"}]});
        assert_eq!(session_status(&state, 1), "WaitingPermission");
        assert_eq!(session_status(&state, 2), "");
    }

    #[test]
    fn a_session_uses_the_model_its_options_name() {
        let state = json!({"agent_sessions": [{"config_options": [
            {"id": "model", "current": "fixture-deep"},
        ]}]});
        assert_eq!(session_model(&state, 0).as_deref(), Some("fixture-deep"));
        assert_eq!(session_model(&state, 1), None);
    }
}
