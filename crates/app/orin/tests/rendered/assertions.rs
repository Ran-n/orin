/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/18 20:07:34.238913
+ Revised: 	2026/12/02 19:11:45.220610
*/

//! Custom assertions for the rendered tests, each checking one fact about what the window shows.

use anyhow::{Result, ensure};
use serde_json::Value;

use super::{
    driver::AppDriver,
    pixels, snapshots,
    state::{control_enabled, control_height, has_control},
};

/// Every control in `ids` is drawn.
pub fn assert_controls_drawn(state: &Value, ids: &[&str]) -> Result<()> {
    let missing: Vec<&str> = ids
        .iter()
        .copied()
        .filter(|id| !has_control(state, id))
        .collect();
    ensure!(missing.is_empty(), "controls are absent: {missing:?}");
    Ok(())
}

/// Control `id` is not drawn.
pub fn assert_control_absent(state: &Value, id: &str) -> Result<()> {
    ensure!(!has_control(state, id), "control {id} is drawn");
    Ok(())
}

/// Control `id` is drawn and can be used.
pub fn assert_enabled(state: &Value, id: &str) -> Result<()> {
    let enabled = control_enabled(state, id);
    ensure!(
        enabled == Some(true),
        "control {id} is not usable: {enabled:?}"
    );
    Ok(())
}

/// Control `id` is drawn and looks disabled.
pub fn assert_disabled(state: &Value, id: &str) -> Result<()> {
    let enabled = control_enabled(state, id);
    ensure!(
        enabled == Some(false),
        "control {id} is not drawn disabled: {enabled:?}"
    );
    Ok(())
}

/// Control `id` is less than `limit` logical pixels tall.
pub fn assert_shorter_than(state: &Value, id: &str, limit: f64) -> Result<()> {
    let height = control_height(state, id)?;
    ensure!(height < limit, "{id} is {height}px tall, over {limit}px");
    Ok(())
}

/// The window, captured now, matches the reviewed screenshot `name`: it is really drawn, every
/// control is on screen whole and apart, and it looks as the baseline does.
pub fn assert_screen(app: &mut AppDriver, state: &Value, name: &str) -> Result<()> {
    let capture = app.capture_settled()?;
    pixels::assert_real_pixels(&capture)?;
    pixels::assert_visible_controls(&capture, state)?;
    snapshots::assert_snapshot(name, &capture)
}

/// [`assert_screen`] for a window that is mostly background by design, such as Mission control
/// with two tiles.
#[cfg(feature = "agent-fixture")]
pub fn assert_sparse_screen(app: &mut AppDriver, state: &Value, name: &str) -> Result<()> {
    let capture = app.capture_settled()?;
    pixels::assert_drawn_rows(&capture, pixels::SPARSE_ROWS)?;
    pixels::assert_visible_controls(&capture, state)?;
    snapshots::assert_snapshot(name, &capture)
}

#[cfg(test)]
mod tests;
