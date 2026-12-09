/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 16:35:20.091850
+ Revised: 	2026/12/02 16:35:20.091850
*/

//! A real right-click on an agent's row opens the session's menu with Rename and Close: the button
//! Windows reports is the one the user pressed, which a posted message can't show.

use super::{RealInput, center};
use crate::rendered::{
    agent_flow::{session, two_engines},
    state::{WIDE, has_control},
};
use anyhow::Result;

pub fn a_right_click_on_an_agent_row_opens_its_menu() -> Result<()> {
    let Some(input) = RealInput::take()? else {
        return Ok(());
    };
    let mut app = input.start(two_engines())?;
    app.resize(WIDE.0, WIDE.1)?;
    app.press("ctrl-n")?;
    app.wait_for("a session's row", |state| {
        session(state).is_some_and(|agent| agent["status"] == "Ready")
            && has_control(state, "agent-session-0")
    })?;
    input.right_click(center(&mut app, "agent-session-0")?)?;
    app.wait_for("the row's menu", |state| {
        has_control(state, "agent-row-rename") && has_control(state, "agent-row-close")
    })?;
    app.shutdown()
}
