// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/30 03:59:33.754801
//+ Revised: 	2026/11/30 04:53:37.614539
// -----------------------------------------------------------------------------

//! The account's picture and display name, against the stand-in service, in the dark and the light
//! theme: a picture chosen through the picker shows in the card and the title bar, a new name in
//! the Accounts menu, removing the picture brings the letter back, a dropped picture replaces it,
//! and a restart without the service draws the cached picture. The avatar's centre is checked in
//! the pixels each time.

use super::{
    assertions::assert_screen,
    driver::AppDriver,
    fixture::LaunchOptions,
    state::{NARROW, Viewport, WIDE, has_control},
};
use anyhow::{Context, Result, ensure};
use image::{Rgb, RgbImage};
use orin_account::testing::FakeService;
use serde_json::Value;
use std::path::PathBuf;

const USERNAME: &str = "orin_painter";
const PASSWORD: &str = "correct horse battery";
const DISPLAY_NAME: &str = "Ran Hash";
const BLUE: [u8; 3] = [40, 110, 220];
const RED: [u8; 3] = [210, 50, 40];

fn options(service: &FakeService) -> LaunchOptions {
    LaunchOptions {
        open_project: true,
        env: vec![("ORIN_ACCOUNT_SERVICE".into(), service.url().into())],
        ..LaunchOptions::default()
    }
}

pub fn the_picture_and_name_show_everywhere_and_after_a_restart() -> Result<()> {
    for theme in ["dark", "light"] {
        one_theme(theme).with_context(|| format!("in the {theme} theme"))?;
    }
    Ok(())
}

fn one_theme(theme: &str) -> Result<()> {
    let service = FakeService::start();
    service.add_account(USERNAME, PASSWORD);
    let mut app = signed_in(&service, theme)?;
    choose(&mut app, theme)?;
    rename(&mut app, &service, theme)?;
    remove(&mut app, &service, theme)?;
    let red = picture(&app, "red.png", RED)?;
    app.drop_picture(&red)?;
    let state = wait_for_picture(&mut app, 2)?;
    assert_centre(&mut app, &state, "orin-account-avatar", RED)?;
    ensure!(
        service
            .picture(USERNAME)
            .is_some_and(|(revision, _)| revision == 2)
    );
    restart_without_the_service(app, theme)
}

/// Orin signed in through the card, on Settings › Accounts, in `theme`.
fn signed_in(service: &FakeService, theme: &str) -> Result<AppDriver> {
    let mut app = AppDriver::start_with(options(service))?;
    app.resize(WIDE.0, WIDE.1)?;
    app.workspace().wait_loaded()?;
    app.orin_account().open_signed_out()?;
    if theme == "light" {
        app.click("settings-section-appearance")?;
        app.settings().choose_theme("light")?;
        app.click("settings-section-accounts")?;
        app.orin_account().wait_until("signed_out", "sign-in")?;
    }
    app.orin_account()
        .type_into("orin-account-username", USERNAME)?;
    app.orin_account()
        .type_into("orin-account-password", PASSWORD)?;
    app.orin_account().press("sign-in")?;
    app.wait_for("signed in with the devices listed", |state| {
        account(state)["state"] == "signed_in"
            && account(state)["devices"] == 1
            && has_control(state, "orin-account-choose-picture")
    })?;
    Ok(app)
}

/// Choose picture… with the picker answering a blue picture: the card and the title bar show it.
fn choose(app: &mut AppDriver, theme: &str) -> Result<()> {
    let blue = picture(app, "blue.png", BLUE)?;
    app.answer_next_pick(&blue)?;
    app.orin_account().press("choose-picture")?;
    let state = wait_for_picture(app, 1)?;
    assert_centre(app, &state, "orin-account-avatar", BLUE)?;
    assert_centre(app, &state, "open-accounts", BLUE)?;
    assert_screen(app, &state, &format!("orin-account-picture-{theme}-1280"))?;
    let state = at(app, NARROW)?;
    assert_screen(app, &state, &format!("orin-account-picture-{theme}-1000"))?;
    at(app, WIDE)?;
    Ok(())
}

/// A new display name, saved with Enter, shows in the Accounts menu over `@username`.
fn rename(app: &mut AppDriver, service: &FakeService, theme: &str) -> Result<()> {
    app.orin_account()
        .replace_in("orin-account-display-name", DISPLAY_NAME)?;
    app.press("enter")?;
    app.wait_for("the name saved", |state| {
        account(state)["display_name"] == DISPLAY_NAME && account(state)["profile_busy"].is_null()
    })?;
    ensure!(service.display_name(USERNAME).as_deref() == Some(DISPLAY_NAME));
    let state = app.title_bar().open_account_menu()?;
    assert_centre(app, &state, "account-menu-avatar", BLUE)?;
    assert_screen(app, &state, &format!("account-menu-profile-{theme}-1280"))?;
    app.press("escape")?;
    Ok(())
}

/// Remove picture: the letter comes back, here and on the service.
fn remove(app: &mut AppDriver, service: &FakeService, theme: &str) -> Result<()> {
    app.orin_account().press("remove-picture")?;
    let state = app.wait_for("the letter back", |state| {
        account(state)["face"] == "letter" && account(state)["profile_busy"].is_null()
    })?;
    ensure!(
        service.picture(USERNAME).is_none(),
        "removed on the service"
    );
    let capture = app.capture_settled()?;
    let centre = centre_of(&capture, &state, "orin-account-avatar")?;
    ensure!(!near(centre, BLUE), "the picture still shows: {centre:?}");
    assert_screen(app, &state, &format!("orin-account-letter-{theme}-1280"))
}

/// Started again without the service: the cached picture shows before, and without, any answer.
fn restart_without_the_service(app: AppDriver, theme: &str) -> Result<()> {
    let mut app = app.restart_as(LaunchOptions {
        open_project: true,
        ..LaunchOptions::default()
    })?;
    app.resize(WIDE.0, WIDE.1)?;
    // It opens on Settings › Accounts, where the last run left it.
    let state = app.wait_for("the cached picture", |state| {
        account(state)["face"] == "picture" && account(state)["state"] == "unreachable"
    })?;
    assert_centre(&mut app, &state, "open-accounts", RED)?;
    // The card says the service can't be reached once (it said it twice before).
    assert_screen(
        &mut app,
        &state,
        &format!("orin-account-not-checked-{theme}-1280"),
    )?;
    let state = app.title_bar().open_account_menu()?;
    assert_centre(&mut app, &state, "account-menu-avatar", RED)?;
    assert_screen(
        &mut app,
        &state,
        &format!("account-menu-cached-{theme}-1280"),
    )?;
    app.press("escape")?;
    app.shutdown()?;
    app.assert_log_file_keeps_private(&[PASSWORD, USERNAME, DISPLAY_NAME])
}

fn account(state: &Value) -> &Value {
    &state["orin_account"]
}

/// Wait until the picture of `revision` is drawn and nothing is being sent.
fn wait_for_picture(app: &mut AppDriver, revision: u64) -> Result<Value> {
    app.wait_for(&format!("picture {revision} drawn"), |state| {
        account(state)["picture_revision"] == revision
            && account(state)["face"] == "picture"
            && account(state)["profile_busy"].is_null()
    })
}

/// The window at `viewport`, once it has settled there.
fn at(app: &mut AppDriver, (width, height): Viewport) -> Result<Value> {
    app.resize(width, height)?;
    app.wait_for("the new size", |state| {
        state["window_width"].as_f64() == Some(f64::from(width))
            && has_control(state, "orin-account-avatar")
    })
}

/// A flat picture of `rgb`, wider than tall, beside the project.
fn picture(app: &AppDriver, name: &str, rgb: [u8; 3]) -> Result<PathBuf> {
    let path = app.fixture_file(&format!("../{name}"));
    RgbImage::from_pixel(600, 400, Rgb(rgb))
        .save(&path)
        .with_context(|| format!("write {}", path.display()))?;
    Ok(path)
}

/// The control `id`'s centre in the window, captured now, is `rgb`.
fn assert_centre(app: &mut AppDriver, state: &Value, id: &str, rgb: [u8; 3]) -> Result<()> {
    let capture = app.capture_settled()?;
    let centre = centre_of(&capture, state, id)?;
    ensure!(
        near(centre, rgb),
        "{id}'s centre is {centre:?}, not {rgb:?}"
    );
    Ok(())
}

fn centre_of(capture: &RgbImage, state: &Value, id: &str) -> Result<[u8; 3]> {
    let control = state["controls"]
        .as_array()
        .and_then(|controls| controls.iter().find(|control| control["id"] == id))
        .with_context(|| format!("{id} isn't drawn"))?;
    let scale = f64::from(capture.width()) / state["window_width"].as_f64().context("width")?;
    let at = |start: &str, length: &str| {
        let start = control[start].as_f64().unwrap_or_default();
        let length = control[length].as_f64().unwrap_or_default();
        ((start + length / 2.) * scale) as u32
    };
    let (x, y) = (at("x", "width"), at("y", "height"));
    ensure!(
        x < capture.width() && y < capture.height(),
        "{id} is off the capture"
    );
    Ok(capture.get_pixel(x, y).0)
}

fn near(pixel: [u8; 3], rgb: [u8; 3]) -> bool {
    pixel
        .iter()
        .zip(rgb)
        .all(|(got, want)| got.abs_diff(want) <= 8)
}
