// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 13:47:20.053046
//+ Revised: 	2026/11/24 11:25:43.983045
// -----------------------------------------------------------------------------

//! The Supervisor layout: agents | conversation | review, the terminal drawer, hiding, wide
//! review, resizing, reordering, and remembering all of it.

mod reordering;
mod resizing;
mod workbench;
#[cfg(feature = "agent-fixture")]
mod workbench_agents;
mod workbench_editor;

pub use reordering::regions_reorder_and_are_remembered;
pub use resizing::layout_resizes_hides_and_restores_between_runs;
pub use workbench::{choose_workbench, workbench_layout};
#[cfg(feature = "agent-fixture")]
pub use workbench_agents::workbench_conversation_tabs;
pub use workbench_editor::workbench_editor_and_options;

use super::{driver::AppDriver, pixels};
use anyhow::{Context, Result, ensure};
use serde_json::Value;

/// The narrowest each region may be, as the settings define it.
fn minimum(key: &str) -> f64 {
    match key {
        "agents" => 180.0,
        "conversation" => 420.0,
        "review" | "documents" => 240.0,
        _ => 200.0,
    }
}

/// The shown regions as the driver reports them: key, left edge and width.
fn shown(state: &Value) -> Vec<(String, f64, f64)> {
    state["layout"]["shown"]
        .as_array()
        .map(|spans| {
            spans
                .iter()
                .filter_map(|span| {
                    let key = span["id"].as_str()?.to_owned();
                    Some((key, span["left"].as_f64()?, span["width"].as_f64()?))
                })
                .collect()
        })
        .unwrap_or_default()
}

pub fn region_width(state: &Value, key: &str) -> Option<f64> {
    shown(state)
        .into_iter()
        .find(|(id, ..)| id == key)
        .map(|(.., width)| width)
}

/// Every shown region is on screen at once: same top edge, left to right in the saved order,
/// no overlap, at least its minimum width, the conversation widest, spanning the window.
pub fn assert_regions_side_by_side(state: &Value, window_width: f64) -> Result<()> {
    let controls = state["controls"].as_array().context("missing controls")?;
    let spans = shown(state);
    ensure!(!spans.is_empty(), "no region is shown: {}", state["layout"]);
    let (mut previous_right, mut top) = (0.0, None);
    for (key, _, _) in &spans {
        let bounds = controls
            .iter()
            .find(|control| control["id"] == format!("region-{key}"))
            .with_context(|| format!("region {key} is not visible"))?;
        let value = |name: &str| bounds[name].as_f64().unwrap_or(-1.0);
        let (x, y, width) = (value("x"), value("y"), value("width"));
        ensure!(
            width >= minimum(key) - 1.0,
            "{key} is {width}px, below its minimum"
        );
        ensure!(
            x >= previous_right - 1.0,
            "{key} overlaps the region to its left"
        );
        let top = *top.get_or_insert(y);
        ensure!(
            (y - top).abs() < 1.0,
            "{key} is not beside the other regions"
        );
        previous_right = x + width;
    }
    ensure!(
        (previous_right - window_width).abs() <= 2.0,
        "regions end at {previous_right}px in a {window_width}px window"
    );
    if let Some(conversation) = region_width(state, "conversation") {
        let widest = spans.iter().map(|(.., width)| *width).fold(0.0, f64::max);
        ensure!(
            conversation >= widest,
            "the conversation is not the widest region: {spans:?}"
        );
    }
    Ok(())
}

pub(super) fn assert_capture(app: &mut AppDriver, state: &Value, name: &str) -> Result<()> {
    super::assertions::assert_screen(app, state, name)
}

/// The sizes the layout is checked at for clipping, beyond the snapshot sizes.
const CHECKED_SIZES: [(u32, u32); 2] = [(1440, 860), (1000, 680)];

/// At each checked size every region sits side by side and no control is clipped or overlapped.
pub(super) fn assert_fits_every_size(app: &mut AppDriver) -> Result<()> {
    for (width, height) in CHECKED_SIZES {
        app.resize(width, height)?;
        let state = app.state()?;
        assert_regions_side_by_side(&state, width as f64)?;
        let capture = app.capture_settled()?;
        pixels::assert_visible_controls(&capture, &state)?;
    }
    app.resize(1280, 800)
}
