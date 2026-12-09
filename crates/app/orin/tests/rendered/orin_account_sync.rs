// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/30 03:59:33.824750
//+ Revised: 	2026/11/30 03:59:33.824750
// -----------------------------------------------------------------------------

//! Preferences following the account between two runs of Orin, each with its own settings file,
//! signed in to the same stand-in account: the light theme, the Workbench layout, a changed shortcut
//! and a Settings › Agents choice made in the first show in the second, which shows "Your
//! account's preferences were applied"; the dark theme chosen there shows in the first when it
//! starts again. Offline, the card waits for a connection and Retry sends the change once it is
//! back; with the switch off nothing is sent. No request ever holds a path or the project.

use super::{
    assertions::assert_screen,
    driver::{AppDriver, Wait},
    fixture::LaunchOptions,
    state::{NARROW, WIDE, has_control},
};
use anyhow::{Result, ensure};
use orin_account::testing::{FakeService, Fault};
use serde_json::Value;
use std::time::{Duration, Instant};

const USERNAME: &str = "orin_traveller";
const PASSWORD: &str = "correct horse battery";
const SAVE: &str = "PUT /v1/preferences";

fn options(service: &FakeService) -> LaunchOptions {
    LaunchOptions {
        open_project: true,
        env: vec![("ORIN_ACCOUNT_SERVICE".into(), service.url().into())],
        ..LaunchOptions::default()
    }
}

pub fn preferences_follow_the_account_both_ways_offline_and_off() -> Result<()> {
    let service = FakeService::start();
    service.add_account(USERNAME, PASSWORD);
    let mut first = signed_in(&service)?;
    change_four(&mut first, &service)?;
    let mut second = signed_in(&service)?;
    applied_here(&mut second)?;
    second.settings().section("appearance")?;
    second.settings().choose_theme("dark")?;
    wait_saved(&service, |document| document["theme"] == "dark")?;
    let first = started_again(first, &service)?;
    offline_then_back(&mut second, &service)?;
    switched_off(&mut second, &service)?;
    second.shutdown()?;
    let mut first = first;
    first.shutdown()?;
    first.assert_log_file_keeps_private(&[PASSWORD, USERNAME])?;
    second.assert_log_file_keeps_private(&[PASSWORD, USERNAME])
}

/// Orin signed in through the card, on Settings › Accounts, once the first sync is done.
fn signed_in(service: &FakeService) -> Result<AppDriver> {
    let mut app = AppDriver::start_with(options(service))?;
    app.resize(WIDE.0, WIDE.1)?;
    app.workspace().wait_loaded()?;
    app.orin_account().open_signed_out()?;
    app.orin_account()
        .type_into("orin-account-username", USERNAME)?;
    app.orin_account()
        .type_into("orin-account-password", PASSWORD)?;
    app.orin_account().press("sign-in")?;
    app.wait_for("signed in and synced", |state| {
        account(state)["state"] == "signed_in" && account(state)["sync"] == "synced"
    })?;
    Ok(app)
}

/// The light theme, the Workbench layout, Ctrl+Alt+A for Show All agents and Settings › Agents'
/// Send the open file off, all sent.
fn change_four(app: &mut AppDriver, service: &FakeService) -> Result<()> {
    app.settings().section("appearance")?;
    app.settings().choose_theme("light")?;
    app.settings().section("layout")?;
    app.click("layout-workbench")?;
    app.settings().section("keyboard")?;
    app.click("key-show_all_agents")?;
    app.press("ctrl-alt-a")?;
    app.wait_for("the new key", |state| {
        has_control(state, "key-reset-show_all_agents")
    })?;
    app.settings().section("agents")?;
    app.click("agents-send-open-file")?;
    wait_saved(service, |document| {
        document["theme"] == "light"
            && document["layout"] == "workbench"
            && document["keymaps"]["windows"]["show_all_agents"][0] == "ctrl-alt-a"
            && document["agent_chat"]["send_open_file"] == false
    })?;
    let text = service
        .preferences(USERNAME)
        .1
        .unwrap_or_default()
        .to_string();
    let scratch = app.scratch().display().to_string().replace('\\', "\\\\");
    ensure!(
        !text.contains(&scratch) && !text.contains("fixture"),
        "a path was sent: {text}"
    );
    Ok(())
}

/// The second run took the account's preferences and says so in the card.
fn applied_here(app: &mut AppDriver) -> Result<()> {
    let state = app.wait_for("the account's preferences", |state| {
        state["theme"] == "light" && state["layout"]["kind"] == "workbench"
    })?;
    ensure!(
        account(&state)["sync_notice"] == true,
        "the card doesn't say they were applied"
    );
    let saved = app.wait_for_saved("the shortcut and the Agents choice", |saved| {
        saved["keymap"]["overrides"]["show_all_agents"][0] == "ctrl-alt-a"
            && saved["agent_chat"]["send_open_file"] == false
    })?;
    ensure!(
        saved["account"]["before_sync"]["theme"] == "gruvbox_dark",
        "{saved}"
    );
    assert_screen(app, &state, "orin-account-sync-applied-light-1280")?;
    app.resize(NARROW.0, NARROW.1)?;
    let state = app.wait_for("the narrow card", |state| {
        state["window_width"].as_f64() == Some(f64::from(NARROW.0))
            && has_control(state, "orin-account-sync-keep")
    })?;
    assert_screen(app, &state, "orin-account-sync-applied-light-1000")?;
    app.resize(WIDE.0, WIDE.1)?;
    app.orin_account().press("sync-dismiss")?;
    app.wait_for("dismissed", |state| account(state)["sync_notice"] == false)?;
    Ok(())
}

/// The first run, started again with its own settings, shows the dark theme chosen in the second.
fn started_again(app: AppDriver, service: &FakeService) -> Result<AppDriver> {
    let mut app = app.restart_as(options(service))?;
    app.resize(WIDE.0, WIDE.1)?;
    app.wait_for("the other computer's theme", |state| {
        state["theme"] == "dark" && account(state)["sync"] == "synced"
    })?;
    Ok(app)
}

/// Offline the card waits for a connection; Retry sends the change once the service is back.
fn offline_then_back(app: &mut AppDriver, service: &FakeService) -> Result<()> {
    service.fail(SAVE, Fault::CutOff);
    app.settings().choose_theme("gruvbox_light")?;
    app.settings().section("accounts")?;
    // An answer cut off is heard as lost only once the client stops waiting for the rest.
    let wait = Wait {
        within: Duration::from_secs(45),
        ..Wait::default()
    };
    let state = app.wait_for_with("waiting for a connection", wait, |state| {
        account(state)["sync"] == "offline" && has_control(state, "orin-account-sync-retry")
    })?;
    assert_screen(app, &state, "orin-account-sync-offline-light-1280")?;
    service.heal(SAVE);
    app.orin_account().press("sync-retry")?;
    wait_saved(service, |document| document["theme"] == "gruvbox_light")?;
    Ok(())
}

/// The switch off: a change stays on this computer.
fn switched_off(app: &mut AppDriver, service: &FakeService) -> Result<()> {
    app.orin_account().press("sync")?;
    app.settings().section("appearance")?;
    app.settings().choose_theme("dark")?;
    app.settings().section("accounts")?;
    let state = app.wait_for("the switch off", |state| account(state)["sync"] == "off")?;
    assert_screen(app, &state, "orin-account-sync-off-dark-1280")?;
    std::thread::sleep(Duration::from_secs(5));
    let theme = service.preferences(USERNAME).1.unwrap_or_default()["theme"].clone();
    ensure!(
        theme == "gruvbox_light",
        "sent with the switch off: {theme}"
    );
    Ok(())
}

fn account(state: &Value) -> &Value {
    &state["orin_account"]
}

/// Wait until the account's document, as the stand-in holds it, satisfies `holds`.
fn wait_saved(service: &FakeService, holds: impl Fn(&Value) -> bool) -> Result<()> {
    let deadline = Instant::now() + Duration::from_secs(20);
    loop {
        let document = service.preferences(USERNAME).1.unwrap_or_default();
        if holds(&document) {
            return Ok(());
        }
        ensure!(
            Instant::now() < deadline,
            "the account never had it: {document}"
        );
        std::thread::sleep(Duration::from_millis(100));
    }
}
