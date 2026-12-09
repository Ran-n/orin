/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 16:35:19.890539
+ Revised: 	2026/12/02 16:35:19.890539
*/

//! A long reply read with its message pinned: in a short window, two reports, then the wheel
//! turned back into the second; the second message stays at the top, and a click on it scrolls
//! back to it; in the dark and the light theme.

use super::{capture, has, prompt, session};
use crate::rendered::driver::AppDriver;
use anyhow::{Result, bail};
use serde_json::Value;
use std::{thread, time::Duration};

const PINNED: &str = "conversation-pinned-message";

fn reported(app: &mut AppDriver, times: usize) -> Result<()> {
    prompt(app, "Report your progress.")?;
    app.wait_for("the report", |state| {
        session(state).is_some_and(|agent| {
            agent["status"] == "Ready"
                && agent["messages"].to_string().matches("## Summary").count() == times
        })
    })?;
    Ok(())
}

/// Turn the wheel back a notch at a time until the top of the list is inside the second reply,
/// below its message, which then pins.
fn scrolled_into_the_reply(app: &mut AppDriver) -> Result<Value> {
    for _ in 0..12 {
        app.scroll_below("agent-prompt", -160., 1)?;
        thread::sleep(Duration::from_millis(200));
        let state = app.state()?;
        if has(&state, PINNED) {
            return Ok(state);
        }
    }
    bail!("no message pinned while scrolling back through the reply")
}

pub fn a_long_reply_keeps_its_message_pinned() -> Result<()> {
    for theme in ["dark", "light"] {
        let mut app = AppDriver::start_with_agent()?;
        app.resize(1280, 680)?;
        if theme == "light" {
            app.title_bar().open_settings()?;
            app.settings().choose_theme("light")?;
            app.settings().close()?;
        }
        super::start_the_agent(&mut app)?;
        reported(&mut app, 1)?;
        reported(&mut app, 2)?;
        let state = scrolled_into_the_reply(&mut app)?;
        capture(&mut app, &state, &format!("agent-pinned-{theme}-1280"))?;
        app.click(PINNED)?;
        app.wait_for("back at the message", |state| !has(state, PINNED))?;
        app.shutdown()?;
    }
    Ok(())
}
