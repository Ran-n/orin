/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/01 03:18:52.242854
+ Revised: 	2026/12/02 16:35:21.959980
*/

//! Carrying an Orin conversation over to another engine: while a permission waits, the other
//! engines' models are greyed; once the turn is over, Claude's model moves the ChatGPT
//! conversation to Claude Code, with a spinner on the model chip and "Switching to …" in the
//! message box meanwhile, then a line marking the switch; the next answer comes from Claude Code,
//! which was handed the conversation. In the dark and the light theme, at 1280 and 1000 px.

use super::{
    CLAUDE_DEEP, capture, has, models_read, prompt, session, two_engines, wait_permission,
};
use crate::rendered::{driver::AppDriver, state::control_enabled};
use anyhow::{Context, Result, ensure};
use serde_json::Value;

/// The fixture holds the handoff a few seconds, long enough to see the switch under way.
const SLOW_HANDOFF: (&str, &str) = ("ORIN_ACP_FIXTURE_MODE", "slow-handoff");

pub fn a_conversation_carries_over_to_another_engine() -> Result<()> {
    for theme in ["dark", "light"] {
        let mut options = two_engines();
        options
            .env
            .push((SLOW_HANDOFF.0.to_owned(), SLOW_HANDOFF.1.to_owned()));
        let mut app = AppDriver::start_with(options)?;
        if theme == "light" {
            app.title_bar().open_settings()?;
            app.settings().choose_theme("light")?;
            app.settings().close()?;
        }
        models_read(&mut app)?;
        talk_on_chatgpt(&mut app, theme)?;
        move_to_claude(&mut app, theme)?;
        answered_by_claude(&mut app)?;
        app.shutdown()?;
    }
    Ok(())
}

/// A ChatGPT session asks to edit a file: its model menu greys Claude's models meanwhile. The
/// edit is approved, which ends the turn.
fn talk_on_chatgpt(app: &mut AppDriver, theme: &str) -> Result<()> {
    app.resize(1280, 800)?;
    app.click("start-orin")?;
    app.wait_for("a session on Codex", |state| {
        session(state)
            .is_some_and(|agent| agent["status"] == "Ready" && agent["provider"] == "codex")
    })?;
    prompt(app, "Fix the greeting")?;
    wait_permission(app)?;
    app.click("agent-option-chip-model")?;
    let state = app.wait_for("the model menu while asking", |state| {
        has(state, CLAUDE_DEEP)
    })?;
    ensure!(
        control_enabled(&state, CLAUDE_DEEP) == Some(false),
        "another engine's model waits while the agent asks"
    );
    capture(app, &state, &format!("agent-models-waiting-{theme}-1280"))?;
    app.press("escape")?;
    app.wait_for("the menu closed", |state| !has(state, CLAUDE_DEEP))?;
    super::approve(app)?;
    // The review turns to Changes once it lists the written file; the pictures that follow show
    // it there, so they wait for it rather than race it.
    app.wait_for("the turn over, its change in Changes", |state| {
        session(state).is_some_and(|agent| agent["status"] == "Ready")
            && state["open_review_tab"] == "changes"
            && state["changes"]["diff_text"]
                .as_str()
                .is_some_and(|diff| diff.contains("Created with Orin"))
    })?;
    Ok(())
}

/// The switch: under way, then done, with the marker in the conversation; at both widths.
fn move_to_claude(app: &mut AppDriver, theme: &str) -> Result<()> {
    app.click("agent-option-chip-model")?;
    app.wait_for("the model menu", |state| {
        control_enabled(state, CLAUDE_DEEP) == Some(true)
    })?;
    app.click(CLAUDE_DEEP)?;
    let state = app.wait_for("the switch under way", |state| switching(state).is_some())?;
    ensure!(
        switching(&state).as_deref() == Some("Fixture Deep · Claude"),
        "the chip and the message box name the model it moves to"
    );
    capture(app, &state, &format!("agent-switching-{theme}-1280"))?;
    let state = app.wait_for("the conversation on Claude Code", moved)?;
    capture(app, &state, &format!("agent-switched-{theme}-1280"))?;
    app.resize(1000, 800)?;
    let state = app.wait_for("the narrow window", moved)?;
    capture(app, &state, &format!("agent-switched-{theme}-1000"))?;
    app.resize(1280, 800)?;
    app.wait_for_saved("the engine and model remembered", |saved| {
        saved["selected_provider"] == "claude"
            && saved["agent_options"]["claude"]["model"] == "fixture-deep"
    })?;
    Ok(())
}

/// The next message reaches Claude Code, which was handed the conversation.
fn answered_by_claude(app: &mut AppDriver) -> Result<()> {
    prompt(app, "what came before")?;
    let state = app.wait_for("Claude Code's answer", |state| {
        last_message(state).is_some_and(|text| text.starts_with("I was handed: "))
    })?;
    let said = last_message(&state).context("an answer")?;
    ensure!(
        said.contains("Updated src/main.rs."),
        "the handoff held the conversation's last reply: {said}"
    );
    Ok(())
}

/// The model the first conversation moves to, while it does.
fn switching(state: &Value) -> Option<String> {
    let to = &state["agent_switching"].as_array()?.first()?["to"];
    to.as_str().map(str::to_owned)
}

/// The first conversation runs on Claude Code with the switch marked, and its history kept.
fn moved(state: &Value) -> bool {
    session(state).is_some_and(|agent| {
        let messages = agent["messages"].as_array();
        let roles: Vec<&str> = messages
            .into_iter()
            .flatten()
            .filter_map(|message| message["role"].as_str())
            .collect();
        agent["provider"] == "claude"
            && agent["status"] == "Ready"
            && roles.first() == Some(&"User")
            && roles.contains(&"Switch")
    }) && switching(state).is_none()
}

fn last_message(state: &Value) -> Option<String> {
    let messages = session(state)?["messages"].as_array()?;
    messages.last()?["text"].as_str().map(str::to_owned)
}
