//! A real right-click on a Files row opens the row's menu with Mention in agent message: the
//! button Windows reports is the one the user pressed, which a posted message can't show.

use super::{center, on_the_project};
use crate::rendered::{real_input::RealInput, state::has_control};
use anyhow::Result;

pub fn a_right_click_on_a_files_row_opens_its_menu() -> Result<()> {
    let Some(input) = RealInput::take()? else {
        return Ok(());
    };
    let mut app = on_the_project(&input)?;
    app.wait_for("the Files row", |state| {
        has_control(state, "file:README.md")
    })?;
    input.right_click(center(&mut app, "file:README.md")?)?;
    app.wait_for("the row's menu", |state| has_control(state, "file-mention"))?;
    app.shutdown()
}
