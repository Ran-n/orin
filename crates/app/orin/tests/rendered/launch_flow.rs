/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 16:35:20.063843
+ Revised: 	2026/12/02 16:35:20.063843
*/

//! Settings › Agents › Launch: Claude Code's block with a variable, a name that isn't one (outlined,
//! with why) and a wrapper that isn't there, outlined once its field is left; in the dark and the
//! light theme.

use super::{
    assertions::{assert_enabled, assert_screen},
    driver::AppDriver,
    fixture::LaunchOptions,
    privacy,
    state::control_enabled,
};

use anyhow::{Result, ensure};
use serde_json::json;
use std::{fs, thread, time::Duration};

const WRAPPER: &str = "agents-launch-claude-wrapper";

/// Control `id` is drawn.
fn has(state: &serde_json::Value, id: &str) -> bool {
    control_enabled(state, id).is_some()
}

fn settings(theme: &str) -> serde_json::Value {
    json!({
        "schema_version": 3,
        "appearance": {"theme": theme},
        "agent_launch": {"claude": {
            "env": [
                {"name": "ANTHROPIC_BASE_URL", "value": "http://localhost:8080"},
                {"name": "1BAD", "value": "x"}
            ],
            "wrapper": "C:/no/such/folder/sandbox.exe"
        }}
    })
}

pub fn the_launch_settings_are_drawn() -> Result<()> {
    for theme in ["dark", "light"] {
        let scratch = privacy::scratch()?;
        fs::write(
            scratch.path().join("settings.json"),
            settings(theme).to_string(),
        )?;
        let options = LaunchOptions {
            open_project: true,
            ..LaunchOptions::default()
        };
        let mut app = AppDriver::start_in(scratch, options)?;
        app.resize(1280, 900)?;
        app.workspace().wait_loaded()?;
        app.title_bar().open_settings()?;
        app.settings().section("agents")?;
        let mut state = app.state()?;
        for _ in 0..16 {
            if has(&state, WRAPPER) && has(&state, "agents-launch-gemini-add") {
                break;
            }
            app.window.wheel(760.0, 500.0, -3)?;
            thread::sleep(Duration::from_millis(150));
            state = app.state()?;
        }
        ensure!(
            has(&state, WRAPPER),
            "the Launch section never came on screen"
        );
        assert_enabled(&state, "agents-launch-claude-add")?;
        // Into the wrapper's field and out again: the program is looked for, and isn't there.
        app.click(WRAPPER)?;
        app.click("agents-launch-claude-value-0")?;
        thread::sleep(Duration::from_millis(300));
        let state = app.state()?;
        assert_screen(&mut app, &state, &format!("settings-agents-launch-{theme}"))?;
        app.shutdown()?;
    }
    Ok(())
}
