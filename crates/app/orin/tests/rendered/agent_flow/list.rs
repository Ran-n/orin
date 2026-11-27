// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 13:47:19.892135
//+ Revised: 	2026/11/18 20:07:46.073789
// -----------------------------------------------------------------------------

//! The agents region: one row per session, a click switches the conversation, × closes one.

use super::{has, session};
use crate::rendered::driver::AppDriver;
use anyhow::{Result, ensure};
use serde_json::Value;

fn sessions(state: &Value) -> usize {
    state["agent_sessions"].as_array().map_or(0, Vec::len)
}

/// Start a second session of the fixture agent from + New agent.
pub(crate) fn start_another(app: &mut AppDriver) -> Result<()> {
    app.click("new-agent")?;
    app.wait_for("new agent menu", |state| has(state, "new-agent-claude"))?;
    app.click("new-agent-claude")?;
    app.wait_for("two sessions", |state| {
        sessions(state) == 2 && has(state, "agent-session-1")
    })?;
    Ok(())
}

pub fn agent_list() -> Result<()> {
    let mut app = AppDriver::start_with_agent()?;
    app.resize(1280, 800)?;
    ensure!(
        !has(&app.state()?, "agent-session-0"),
        "a row before any session started"
    );
    app.click("start-claude")?;
    app.wait_for("first session ready", |state| {
        session(state).is_some_and(|agent| agent["status"] == "Ready")
            && has(state, "agent-session-0")
    })?;
    start_another(&mut app)?;
    let state = app.wait_for("the new session selected", |state| {
        state["active_agent"] == 1
    })?;
    ensure!(has(&state, "close-agent-1"), "the selected row shows its ×");
    app.click("agent-session-0")?;
    app.wait_for("first session selected", |state| state["active_agent"] == 0)?;
    app.click("close-agent-0")?;
    let state = app.wait_for("one session left", |state| sessions(state) == 1)?;
    ensure!(
        !has(&state, "agent-session-1"),
        "the closed session still has a row"
    );
    app.shutdown()
}
