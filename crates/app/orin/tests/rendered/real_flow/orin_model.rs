/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/01 01:23:07.118568
+ Revised: 	2026/12/02 16:35:22.944410
*/

//! Ctrl+N through Windows starts Orin (on Codex, the default engine), and a real click on Claude's
//! model in its model menu moves the empty session to Claude Code with that model. Ctrl+Shift+N
//! through Windows opens a chat in a window of its own.

use super::{RealInput, center};
use crate::rendered::{
    agent_flow::{CLAUDE_DEEP, models_read, session, two_engines},
    pages::chat::chat_windows,
    state::{WIDE, has_control},
};
use anyhow::{Context, Result, ensure};
use windows::Win32::UI::Input::KeyboardAndMouse::{VK_CONTROL, VK_N, VK_SHIFT};

pub fn ctrl_n_starts_orin_and_a_click_moves_it_to_claude() -> Result<()> {
    let Some(input) = RealInput::take()? else {
        return Ok(());
    };
    let mut app = input.start(two_engines())?;
    app.resize(WIDE.0, WIDE.1)?;
    models_read(&mut app)?;
    input.keys(&[VK_CONTROL], VK_N)?;
    app.wait_for("Orin started by Ctrl+N", |state| {
        session(state).is_some_and(|agent| agent["status"] == "Ready")
            && has_control(state, "agent-option-chip-model")
    })?;
    input.click(center(&mut app, "agent-option-chip-model")?)?;
    app.wait_for("the model menu", |state| has_control(state, CLAUDE_DEEP))?;
    input.click(center(&mut app, CLAUDE_DEEP)?)?;
    app.wait_for("the session on Claude Code", |state| {
        session(state).is_some_and(|agent| agent["provider"] == "claude")
    })?;
    app.shutdown()
}

pub fn ctrl_shift_n_opens_a_chat_window() -> Result<()> {
    let Some(input) = RealInput::take()? else {
        return Ok(());
    };
    let mut app = input.start(two_engines())?;
    models_read(&mut app)?;
    input.keys(&[VK_CONTROL, VK_SHIFT], VK_N)?;
    let chat = app.chat_opened(0)?;
    let state = app.state()?;
    let entry = chat.find(&state).context("the chat window")?;
    ensure!(
        chat_windows(&state).len() == 1 && entry["session"] == 0,
        "Ctrl+Shift+N opened one chat, and no session of the project: {state}"
    );
    app.shutdown()
}
