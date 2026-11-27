// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/11 15:18:35.541331
//+ Revised: 	2026/11/24 07:46:33.630164
// -----------------------------------------------------------------------------

//! Checks the pixels of a capture: that it isn't blank, that controls are drawn inside the window and
//! apart, and that disabled ones look it.

use anyhow::{Context, Result, ensure};

use image::{Rgb, RgbImage};
use serde_json::Value;

/// `GRUVBOX_DARK.disabled_text` and `.disabled_bg` (the default theme); keep in step with `crates/ui/shared/src/theme/`.
const DISABLED_TEXT: [u8; 3] = [0x66, 0x5c, 0x54];

const DISABLED_BG: [u8; 3] = [0x2e, 0x2c, 0x2b];

/// The Gruvbox Dark panel and window colours sit 4 and 6 steps from `DISABLED_BG`, so the fill is
/// matched exactly (flat fills are drawn exactly); a looser match counts the bare panel as dimmed.
const FILL_TOLERANCE: u8 = 1;

const PANEL: [u8; 3] = [0x32, 0x30, 0x2f];

const BACKGROUND: [u8; 3] = [0x28, 0x28, 0x28];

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

#[cfg(test)]
mod tests;

mod controls;
pub use controls::*;
mod rows;
pub use rows::*;
