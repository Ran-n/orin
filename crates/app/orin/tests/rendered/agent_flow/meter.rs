/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 08:27:22.211019
+ Revised: 	2026/12/02 16:35:22.200554
*/

//! The context meter beside Send: hidden under the default threshold, then at 62% in its quiet
//! colour and at 96% in its alarm colour, with the tokens and cost in its state; in the dark and
//! the light theme.

use super::{capture, has, prompt, session, start_the_agent};
use crate::rendered::driver::AppDriver;
use anyhow::{Result, ensure};

const METER: &str = "context-meter";

pub fn context_meter_beside_send() -> Result<()> {
    for theme in ["dark", "light"] {
        let mut app = AppDriver::start_with_agent()?;
        app.resize(1280, 800)?;
        if theme == "light" {
            app.title_bar().open_settings()?;
            app.settings().choose_theme("light")?;
            app.settings().close()?;
        }
        start_the_agent(&mut app)?;
        filled(&mut app, 30, theme)?;
        filled(&mut app, 62, theme)?;
        filled(&mut app, 96, theme)?;
        app.shutdown()?;
    }
    Ok(())
}

/// Ask the fixture to report `percent` of its context used, and check the meter: hidden at or
/// under half, drawn and captured above it.
fn filled(app: &mut AppDriver, percent: u64, theme: &str) -> Result<()> {
    prompt(app, &format!("Use {percent}% of the context"))?;
    let used = percent * 2_000;
    let state = app.wait_for("the usage report", |state| {
        session(state)
            .is_some_and(|agent| agent["status"] == "Ready" && agent["usage"]["used"] == used)
            && has(state, "agent-send")
    })?;
    if percent <= 50 {
        ensure!(!has(&state, METER), "the meter waits for half the context");
        return Ok(());
    }
    let state = app.wait_for("the meter beside Send", |state| has(state, METER))?;
    capture(app, &state, &format!("agent-meter-{percent}-{theme}-1280"))
}
