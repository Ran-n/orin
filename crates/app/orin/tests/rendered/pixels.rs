// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/11 15:18:35.541331
//+ Revised: 	2026/11/29 18:09:38.524009
// -----------------------------------------------------------------------------

//! Checks the pixels of a capture: that it isn't blank, that controls are drawn inside the window and
//! apart, and that disabled ones look it.

use anyhow::{Context, Result, ensure};

use image::{Rgb, RgbImage};
use serde_json::Value;

/// `GRUVBOX_DARK.disabled_text` and `.disabled_bg` (the default theme); keep in step with `crates/ui/shared/src/theme/`.
const DISABLED_TEXT: [u8; 3] = [0x66, 0x5c, 0x54];

const DISABLED_BG: [u8; 3] = [0x24, 0x25, 0x26];

/// The Gruvbox Dark panel and window colour (both `#1d2021`) sits 7, 5 and 5 steps from `DISABLED_BG`, so the fill is
/// matched exactly (flat fills are drawn exactly); a looser match counts the bare panel as dimmed.
const FILL_TOLERANCE: u8 = 1;

const PANEL: [u8; 3] = [0x1d, 0x20, 0x21];

const BACKGROUND: [u8; 3] = [0x1d, 0x20, 0x21];

pub fn assert_disabled_agents(image: &RgbImage, state: &Value) -> Result<()> {
    let controls = state["controls"]
        .as_array()
        .context("state.controls must be an array")?;
    let scale = image.width() as f64
        / state["window_width"]
            .as_f64()
            .unwrap_or(image.width() as f64);
    // The empty conversation's launchers; the unavailable ones must look dimmed.
    for control in controls.iter().filter(|control| {
        control["enabled"] == false
            && control["id"]
                .as_str()
                .is_some_and(|id| id.starts_with("start-"))
    }) {
        let value = |name: &str| control[name].as_f64().unwrap_or_default() * scale;
        let (x, y, width, height) = (
            value("x") as u32,
            value("y") as u32,
            value("width") as u32,
            value("height") as u32,
        );
        let mut text_pixels = 0;
        let mut background_pixels = 0;
        for row in y..(y + height).min(image.height()) {
            for column in x..(x + width).min(image.width()) {
                let pixel = image.get_pixel(column, row);
                if near(pixel, DISABLED_TEXT) {
                    text_pixels += 1;
                }
                if near_within(pixel, DISABLED_BG, FILL_TOLERANCE) {
                    background_pixels += 1;
                }
            }
        }
        ensure!(
            text_pixels > 5 && background_pixels > 20,
            "disabled agent is not visibly dimmed: {control}"
        );
    }
    Ok(())
}

fn near(pixel: &Rgb<u8>, color: [u8; 3]) -> bool {
    near_within(pixel, color, 8)
}

fn near_within(pixel: &Rgb<u8>, color: [u8; 3], tolerance: u8) -> bool {
    pixel
        .0
        .iter()
        .zip(color)
        .all(|(left, right)| left.abs_diff(right) <= tolerance)
}

/// Gruvbox Dark Hard's window, panel and editor ground (`#1d2021`).
pub const HARD_GROUND: [u8; 3] = BACKGROUND;

/// Assert that most of control `control_id`'s area is drawn in `rgb`: it is that region's ground.
pub fn assert_ground(
    image: &RgbImage,
    state: &Value,
    control_id: &str,
    rgb: [u8; 3],
) -> Result<()> {
    let control = state["controls"]
        .as_array()
        .context("state.controls must be an array")?
        .iter()
        .find(|control| control["id"] == control_id)
        .with_context(|| format!("missing control {control_id}"))?;
    let scale = image.width() as f64
        / state["window_width"]
            .as_f64()
            .unwrap_or(image.width() as f64);
    let value = |name: &str| (control[name].as_f64().unwrap_or_default() * scale) as u32;
    let (left, top) = (value("x"), value("y"));
    let right = (left + value("width")).min(image.width());
    let bottom = (top + value("height")).min(image.height());
    let area = (top..bottom).flat_map(|row| (left..right).map(move |column| (column, row)));
    let (total, matching) = area.fold((0_u64, 0_u64), |(total, matching), (column, row)| {
        let hit = near_within(image.get_pixel(column, row), rgb, FILL_TOLERANCE);
        (total + 1, matching + u64::from(hit))
    });
    ensure!(
        total > 0 && matching * 2 > total,
        "{control_id} is not mostly #{:02x}{:02x}{:02x} ({matching} of {total} pixels)",
        rgb[0],
        rgb[1],
        rgb[2]
    );
    Ok(())
}

#[cfg(test)]
mod tests;

mod controls;
pub use controls::*;
mod rows;
pub use rows::*;
