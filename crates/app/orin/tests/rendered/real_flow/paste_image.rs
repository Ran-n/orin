// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/29 03:04:28.971614
//+ Revised: 	2026/11/29 03:04:29.048019
// -----------------------------------------------------------------------------

//! A screenshot pasted with the real Ctrl+V: the picture comes through the Windows clipboard in
//! the "PNG" format and is attached to the message, not typed into it.

use super::{RealInput, center};
use crate::rendered::{
    agent_flow::start_the_agent, fixture::LaunchOptions, real_input::clipboard::Clipboard,
    state::WIDE,
};
use anyhow::{Result, ensure};
use image::{ImageFormat, Rgb, RgbImage};
use std::{io::Cursor, path::PathBuf};
use windows::Win32::UI::Input::KeyboardAndMouse::{VK_CONTROL, VK_V};

pub fn a_pasted_screenshot_is_attached() -> Result<()> {
    let Some(input) = RealInput::take()? else {
        return Ok(());
    };
    let mut app = input.start(LaunchOptions {
        open_project: true,
        agent_program: Some(PathBuf::from(env!("CARGO_BIN_EXE_orin-test-agent"))),
        ..LaunchOptions::default()
    })?;
    app.resize(WIDE.0, WIDE.1)?;
    start_the_agent(&mut app)?;
    // The user's clipboard comes back when `input` is dropped.
    Clipboard::png(screenshot()?).write()?;
    input.click(center(&mut app, "agent-prompt")?)?;
    input.keys(&[VK_CONTROL], VK_V)?;
    let state = app.wait_for("the screenshot attached", |state| {
        crate::rendered::state::has_control(state, "attached-remove-0")
    })?;
    ensure!(
        !crate::rendered::state::has_control(&state, "attached-remove-1"),
        "one paste attaches one picture"
    );
    app.shutdown()
}

/// A small picture, encoded as a screenshot tool would put it on the clipboard.
fn screenshot() -> Result<Vec<u8>> {
    let picture = RgbImage::from_fn(64, 40, |x, _| Rgb([(x * 4) as u8, 90, 160]));
    let mut bytes = Cursor::new(Vec::new());
    picture.write_to(&mut bytes, ImageFormat::Png)?;
    Ok(bytes.into_inner())
}
