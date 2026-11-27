// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 12:25:50.446458
//+ Revised: 	2026/11/18 20:07:43.943399
// -----------------------------------------------------------------------------

//! Reading the window's state as the test driver reports it.

use anyhow::{Context, Result};
use serde_json::Value;

/// A window size the rendered tests draw at: width and height in logical pixels.
pub type Viewport = (u32, u32);

/// The wide window most screenshots are taken in.
pub const WIDE: Viewport = (1280, 800);

/// The narrow window that checks nothing is clipped or crowded.
pub const NARROW: Viewport = (1000, 680);

pub const VIEWPORTS: [Viewport; 2] = [WIDE, NARROW];

pub fn has_control(state: &Value, id: &str) -> bool {
    state["controls"]
        .as_array()
        .is_some_and(|controls| controls.iter().any(|control| control["id"] == id))
}

/// The saved region order, left to right.
pub fn region_order(state: &Value) -> Vec<String> {
    state["layout"]["order"]
        .as_array()
        .map(|order| {
            order
                .iter()
                .filter_map(|key| key.as_str().map(str::to_owned))
                .collect()
        })
        .unwrap_or_default()
}

pub fn control_enabled(state: &Value, id: &str) -> Option<bool> {
    state["controls"]
        .as_array()?
        .iter()
        .find(|control| control["id"] == id)?["enabled"]
        .as_bool()
}

pub fn control_height(state: &Value, id: &str) -> Result<f64> {
    state["controls"]
        .as_array()
        .and_then(|controls| controls.iter().find(|control| control["id"] == id))
        .and_then(|control| control["height"].as_f64())
        .with_context(|| format!("{id} height"))
}

pub fn first_control_with_prefix(state: &Value, prefix: &str) -> Option<String> {
    state["controls"]
        .as_array()?
        .iter()
        .filter_map(|control| control["id"].as_str())
        .find(|id| id.starts_with(prefix))
        .map(str::to_owned)
}
