// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/24 11:25:44.048121
//+ Revised: 	2026/11/24 11:25:44.048121
// -----------------------------------------------------------------------------

//! A Markdown link from the keyboard in the real window: Tab rings it, Enter opens it.

use super::{driver::AppDriver, state::*};
use anyhow::{Context, Result, bail, ensure};
use image::{Rgb, RgbImage};
use serde_json::Value;

/// The README's link to `src/main.rs`, in the preview.
const LINK: &str = "-link-0";
/// More stops than there are between the preview and its link.
const TABS: usize = 12;

/// The row of pixels over the link, inside its ring when it has one.
fn edge(image: &RgbImage, state: &Value) -> Result<Vec<Rgb<u8>>> {
    let controls = state["controls"].as_array().context("controls")?;
    let link = controls
        .iter()
        .find(|control| control["id"].as_str().is_some_and(|id| id.ends_with(LINK)))
        .context("the link is drawn")?;
    let scale = f64::from(image.width()) / state["window_width"].as_f64().context("a width")?;
    let at = |name: &str| link[name].as_f64().unwrap_or_default() * scale;
    let row = (at("y") - scale) as u32;
    let columns = at("x") as u32..(at("x") + at("width")) as u32;
    Ok(columns.map(|x| *image.get_pixel(x, row)).collect())
}

fn uniform(pixels: &[Rgb<u8>]) -> bool {
    !pixels.is_empty() && pixels.iter().all(|pixel| *pixel == pixels[0])
}

/// Tab until the link's ring is drawn.
fn tab_to_the_link(app: &mut AppDriver) -> Result<()> {
    let state = app.state()?;
    let bare = edge(&app.capture_settled()?, &state)?;
    for _ in 0..TABS {
        app.press("tab")?;
        let state = app.state()?;
        let now = edge(&app.capture_settled()?, &state)?;
        if now != bare {
            ensure!(
                uniform(&bare) && uniform(&now),
                "a ring over the whole link"
            );
            return Ok(());
        }
    }
    bail!("no ring after {TABS} tabs");
}

pub fn a_link_is_ringed_and_opened_from_the_keyboard() -> Result<()> {
    let mut app = AppDriver::start()?;
    app.resize(WIDE.0, WIDE.1)?;
    app.explorer().open("README.md")?;
    app.viewer().preview()?;
    app.click("markdown-preview")?;
    tab_to_the_link(&mut app)?;
    app.press("enter")?;
    app.wait_for("the file the link leads to", |state| {
        state["selected_file"] == "src/main.rs"
    })?;
    app.shutdown()
}
