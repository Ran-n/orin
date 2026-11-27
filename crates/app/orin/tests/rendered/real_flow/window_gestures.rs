// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/24 11:25:43.587301
//+ Revised: 	2026/11/24 13:11:26.843289
// -----------------------------------------------------------------------------

//! Gestures on the window itself and its dividers, which Windows or the pointer's capture run.

use super::{center, on_the_project};
use crate::rendered::{
    real_input::{RealInput, in_foreground, on_screen},
    state::WIDE,
};
use anyhow::{Result, ensure};
use serde_json::Value;

/// How far the pointer may be rounded off.
const CLOSE: i32 = 4;

/// Inside the title bar, between the command box and the buttons right of it.
const EMPTY_TITLE: (f64, f64) = (900.0, 12.0);

fn close(a: i32, b: i32) -> bool {
    (a - b).abs() <= CLOSE
}

fn width(state: &Value, region: &str) -> Option<f64> {
    let controls = state["controls"].as_array()?;
    controls
        .iter()
        .find(|control| control["id"] == format!("region-{region}"))?["width"]
        .as_f64()
}

/// The title bar is dragged by Windows' own move loop, which follows the real cursor.
pub fn the_title_bar_moves_the_window_and_it_is_remembered() -> Result<()> {
    let Some(input) = RealInput::take()? else {
        return Ok(());
    };
    let app = on_the_project(&input)?;
    let before = app.window.outside()?;
    let title = on_screen(&app.window, EMPTY_TITLE)?;
    input.drag(title, (90, 60))?;
    let moved = app.window.outside()?;
    ensure!(
        close(moved.left, before.left + 90) && close(moved.top, before.top + 60),
        "moved from {before:?} to {moved:?}"
    );

    let mut app = app.restart()?;
    let again = app.window.outside()?;
    ensure!(
        close(again.left, moved.left) && close(again.top, moved.top),
        "it opened at {again:?}, not {moved:?}"
    );
    app.shutdown()
}

/// The border is dragged by Windows' own size loop.
pub fn the_border_resizes_the_window() -> Result<()> {
    let Some(input) = RealInput::take()? else {
        return Ok(());
    };
    let mut app = on_the_project(&input)?;
    let before = app.window.outside()?;
    let middle = f64::from(WIDE.1) / 2.0;
    let edge = on_screen(&app.window, (f64::from(WIDE.0), middle))?;
    input.drag((edge.0 + 2, edge.1), (80, 0))?;
    let after = app.window.outside()?;
    ensure!(
        close(after.right, before.right + 80) && after.left == before.left,
        "resized from {before:?} to {after:?}"
    );
    app.shutdown()
}

/// Windows first activates the window, which may swallow the click that did it.
pub fn the_first_click_on_an_unfocused_window_counts() -> Result<()> {
    let Some(input) = RealInput::take()? else {
        return Ok(());
    };
    let mut app = on_the_project(&input)?;
    let button = center(&mut app, "open-settings")?;
    input.leave(&app.window)?;
    input.click(button)?;
    app.wait_for("the settings page", |state| state["page"] == "settings")?;
    ensure!(in_foreground(&app.window), "the click did not activate it");
    app.shutdown()
}

/// A divider keeps the pointer it was pressed with while the real button is held.
pub fn a_divider_follows_the_real_button() -> Result<()> {
    let Some(input) = RealInput::take()? else {
        return Ok(());
    };
    let mut app = on_the_project(&input)?;
    let before = width(&app.state()?, "agents").unwrap_or_default();
    let divider = center(&mut app, "divider-agents-conversation")?;
    input.drag(divider, (40, 0))?;
    app.wait_for("agents widened", |state| {
        width(state, "agents").is_some_and(|width| (width - before - 40.0).abs() < 3.0)
    })?;
    app.shutdown()
}
