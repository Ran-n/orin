/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/24 11:25:44.243487
+ Revised: 	2026/12/02 16:35:22.909908
*/

//! What only the real mouse and keyboard can prove: Windows' own move and resize loops, and where
//! the real cursor and the modifiers' state are read rather than the message. One test per gesture.

mod account_form;
#[cfg(feature = "agent-fixture")]
mod agent_row_menu;
#[cfg(feature = "agent-fixture")]
mod composer_key;
mod drop_picture;
mod file_menu;
#[cfg(feature = "agent-fixture")]
mod orin_model;
#[cfg(feature = "agent-fixture")]
mod paste_image;
mod window_gestures;

pub use account_form::the_account_form_takes_tab_and_a_typed_password;
#[cfg(feature = "agent-fixture")]
pub use agent_row_menu::a_right_click_on_an_agent_row_opens_its_menu;
#[cfg(feature = "agent-fixture")]
pub use composer_key::ctrl_shift_i_moves_the_keyboard_to_the_box_and_back;
pub use drop_picture::a_picture_dropped_on_the_avatar_is_taken;
pub use file_menu::a_right_click_on_a_files_row_opens_its_menu;
#[cfg(feature = "agent-fixture")]
pub use orin_model::{
    ctrl_n_starts_orin_and_a_click_moves_it_to_claude, ctrl_shift_n_opens_a_chat_window,
};
#[cfg(feature = "agent-fixture")]
pub use paste_image::a_pasted_screenshot_is_attached;
pub use window_gestures::*;

use super::{
    driver::AppDriver,
    fixture::LaunchOptions,
    real_input::{RealInput, on_screen},
    state::{WIDE, has_control},
};
use anyhow::{Context, Result, ensure};
use image::RgbImage;
use serde_json::Value;
use std::{fs, thread, time::Duration};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    VIRTUAL_KEY, VK_A, VK_C, VK_CONTROL, VK_END, VK_SHIFT, VK_TAB, VK_V, VK_Z,
};

/// Longer than a tooltip waits before it shows.
const TOOLTIP: Duration = Duration::from_millis(1_500);

/// A control's ring, with a pixel for rounding.
const RING: f64 = 3.0;

/// Orin on the fixture project, on screen.
fn on_the_project(input: &RealInput) -> Result<AppDriver> {
    let mut app = input.start(LaunchOptions {
        open_project: true,
        ..LaunchOptions::default()
    })?;
    app.resize(WIDE.0, WIDE.1)?;
    Ok(app)
}

/// Where the centre of the control `id` is on the screen.
fn center(app: &mut AppDriver, id: &str) -> Result<(i32, i32)> {
    let center = app.control_center(id)?;
    on_screen(&app.window, center)
}

fn text(state: &Value) -> &str {
    state["editor_text"].as_str().unwrap_or_default()
}

/// The modifiers are read from the keyboard's state, not from the message a test posts.
pub fn modifier_keys_edit_the_text() -> Result<()> {
    let Some(input) = RealInput::take()? else {
        return Ok(());
    };
    let mut app = on_the_project(&input)?;
    let state = app.explorer().open("README.md")?;
    let original = text(&state).to_owned();
    input.click(center(&mut app, "editor-input")?)?;
    let press = |held: &[VIRTUAL_KEY], key| input.keys(held, key);
    press(&[VK_CONTROL], VK_A)?;
    press(&[VK_CONTROL], VK_C)?;
    press(&[VK_CONTROL], VK_END)?;
    press(&[VK_CONTROL], VK_V)?;
    let twice = format!("{original}{original}");
    app.wait_for("pasted after itself", |state| text(state) == twice)?;
    press(&[VK_CONTROL], VK_Z)?;
    app.wait_for("the paste undone", |state| text(state) == original)?;
    app.shutdown()
}

/// Windows sends the wheel to the window under the real cursor, wherever the keyboard is.
pub fn the_wheel_scrolls_what_is_under_the_cursor() -> Result<()> {
    let Some(input) = RealInput::take()? else {
        return Ok(());
    };
    let mut app = on_the_project(&input)?;
    for number in 0..80 {
        fs::write(app.fixture_file(&format!("z{number:02}.txt")), "text\n")?;
    }
    app.wait_for("the files", |state| has_control(state, "file:z00.txt"))?;
    input.wheel(center(&mut app, "file:z00.txt")?, -6)?;
    app.wait_for("the tree scrolled", |state| {
        !has_control(state, "file:z00.txt")
    })?;
    app.shutdown()
}

/// A tooltip waits for the real cursor to rest on the control.
pub fn hovering_a_button_shows_its_tooltip() -> Result<()> {
    let Some(input) = RealInput::take()? else {
        return Ok(());
    };
    let mut app = on_the_project(&input)?;
    let before = app.capture_settled()?;
    input.move_to(center(&mut app, "open-settings")?)?;
    thread::sleep(TOOLTIP);
    let after = app.window.capture()?;
    let button = area(&app.state()?, "open-settings")?;
    let outside = changed(&before, &after)
        .into_iter()
        .filter(|point| !contains(button, *point))
        .count();
    ensure!(outside > 200, "only {outside} pixels outside the button");
    app.shutdown()
}

/// Tab as the keyboard sends it: a key press and the character that follows it.
pub fn tab_goes_through_the_welcome_page() -> Result<()> {
    let Some(input) = RealInput::take()? else {
        return Ok(());
    };
    let mut app = input.start(LaunchOptions::default())?;
    app.resize(WIDE.0, WIDE.1)?;
    let bare = app.capture_settled()?;
    let mut order = Vec::new();
    for _ in 0..4 {
        input.keys(&[], VK_TAB)?;
        order.push(ringed(&mut app, &bare)?);
    }
    let mut distinct = order.clone();
    distinct.sort();
    distinct.dedup();
    ensure!(distinct.len() == order.len(), "stops repeat: {order:?}");
    input.keys(&[VK_SHIFT], VK_TAB)?;
    let back = ringed(&mut app, &bare)?;
    ensure!(
        back == order[2],
        "Shift+Tab reached {back}, after {order:?}"
    );
    app.shutdown()
}

/// The smallest control around everything that changed since `bare`: the one with the ring.
fn ringed(app: &mut AppDriver, bare: &RgbImage) -> Result<String> {
    let points = changed(bare, &app.capture_settled()?);
    ensure!(!points.is_empty(), "nothing has a ring");
    let state = app.state()?;
    let controls = state["controls"].as_array().context("controls")?;
    let ids = controls.iter().filter_map(|control| control["id"].as_str());
    let mut around = Vec::new();
    for id in ids {
        let area = area(&state, id)?;
        if points.iter().all(|point| contains(area, *point)) {
            around.push((area[2] * area[3], id.to_owned()));
        }
    }
    let smallest = around.into_iter().min_by(|a, b| a.0.total_cmp(&b.0));
    Ok(smallest.context("the ring is on no control")?.1)
}

/// The points where two captures differ.
fn changed(before: &RgbImage, after: &RgbImage) -> Vec<(f64, f64)> {
    let pairs = before.enumerate_pixels().zip(after.pixels());
    pairs
        .filter(|((_, _, before), after)| before != after)
        .map(|((x, y, _), _)| (f64::from(x), f64::from(y)))
        .collect()
}

/// The control `id`'s left, top, width and height, at 100%.
fn area(state: &Value, id: &str) -> Result<[f64; 4]> {
    let controls = state["controls"].as_array().context("controls")?;
    let control = controls
        .iter()
        .find(|control| control["id"] == id)
        .with_context(|| format!("{id} is drawn"))?;
    Ok(["x", "y", "width", "height"].map(|key| control[key].as_f64().unwrap_or_default()))
}

/// Whether a point is in a control or its ring: a focused control's place excludes the ring.
fn contains([left, top, width, height]: [f64; 4], (x, y): (f64, f64)) -> bool {
    let across = left - RING..=left + width + RING;
    let down = top - RING..=top + height + RING;
    across.contains(&x) && down.contains(&y)
}
