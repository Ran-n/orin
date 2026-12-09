/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 16:35:20.119589
+ Revised: 	2026/12/02 16:35:20.119589
*/

//! A real Ctrl+Shift+I from the editor puts the keyboard in the agent's message box, and again
//! gives it back to the editor: a letter typed through Windows lands in the box, then in the file.

use super::{RealInput, center};
use crate::rendered::{
    agent_flow::{session, two_engines},
    state::{WIDE, has_control},
};
use anyhow::Result;
use serde_json::Value;
use windows::Win32::UI::Input::KeyboardAndMouse::{VK_CONTROL, VK_I, VK_Q, VK_SHIFT};

fn draft(state: &Value) -> &str {
    state["agent_drafts"][0]["text"]
        .as_str()
        .unwrap_or_default()
}

fn file_text(state: &Value) -> &str {
    state["editor_text"].as_str().unwrap_or_default()
}

pub fn ctrl_shift_i_moves_the_keyboard_to_the_box_and_back() -> Result<()> {
    let Some(input) = RealInput::take()? else {
        return Ok(());
    };
    let mut app = input.start(two_engines())?;
    app.resize(WIDE.0, WIDE.1)?;
    app.press("ctrl-n")?;
    app.wait_for("a session", |state| {
        session(state).is_some_and(|agent| agent["status"] == "Ready")
    })?;
    app.explorer().open("README.md")?;
    app.wait_for("the editor", |state| has_control(state, "editor-input"))?;
    input.click(center(&mut app, "editor-input")?)?;
    input.keys(&[VK_CONTROL, VK_SHIFT], VK_I)?;
    input.keys(&[], VK_Q)?;
    app.wait_for("the letter in the message box", |state| draft(state) == "q")?;
    input.keys(&[VK_CONTROL, VK_SHIFT], VK_I)?;
    input.keys(&[], VK_Q)?;
    app.wait_for("the letter in the file", |state| {
        file_text(state).contains('q')
    })?;
    app.shutdown()
}
