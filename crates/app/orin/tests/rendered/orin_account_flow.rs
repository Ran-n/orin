// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/29 23:27:57.235596
//+ Revised: 	2026/11/30 01:00:26.311230
// -----------------------------------------------------------------------------

//! The optional Orin account, against the stand-in service in this test process: create an
//! account and save its code, sign out and in again, a wrong password, recover, an unreachable
//! service, delete the account, and a whole run without an account that asks nothing. Usernames
//! are invented; passwords never reach the driver's state or the log.

use super::{
    assertions::*, driver::AppDriver, fixture::LaunchOptions, pages::orin_account::notice, state::*,
};
use anyhow::{Result, ensure};
use orin_account::testing::FakeService;
use serde_json::Value;

const USERNAME: &str = "orin_tester";
const PASSWORD: &str = "correct horse battery";
const NEW_PASSWORD: &str = "a brand new password";

/// The app on the fixture project at `viewport`, its account requests going to `service`.
fn app_with(service: &FakeService, (width, height): Viewport) -> Result<AppDriver> {
    let mut app = AppDriver::start_with(LaunchOptions {
        open_project: true,
        env: vec![("ORIN_ACCOUNT_SERVICE".into(), service.url().into())],
        ..LaunchOptions::default()
    })?;
    app.resize(width, height)?;
    app.workspace().wait_loaded()?;
    Ok(app)
}

/// Neither the driver's state nor, after quitting, the log holds a password.
fn assert_private(state: &Value) -> Result<()> {
    let text = state.to_string();
    for secret in [PASSWORD, NEW_PASSWORD] {
        ensure!(
            !text.contains(secret),
            "the driver's state holds a password"
        );
    }
    Ok(())
}

fn shut_down_privately(mut app: AppDriver) -> Result<()> {
    app.shutdown()?;
    app.assert_log_file_keeps_private(&[PASSWORD, NEW_PASSWORD, USERNAME])
}

/// Sign in to `USERNAME`, which the stand-in holds already, from the signed-out card; a username
/// the card kept from before is replaced.
fn sign_in(app: &mut AppDriver, password: &str) -> Result<Value> {
    app.orin_account()
        .replace_in("orin-account-username", USERNAME)?;
    app.orin_account()
        .type_into("orin-account-password", password)?;
    app.orin_account().press("sign-in")?;
    app.wait_for("the sign-in answered", |state| {
        state["orin_account"]["state"] != "working"
            && state["orin_account"]["state"] != "signed_out"
            || notice(state).is_some()
    })
}

/// Create the account from the signed-out card, up to its recovery code.
fn create_the_account(app: &mut AppDriver, service: &FakeService) -> Result<()> {
    let state = app.orin_account().open_signed_out()?;
    assert_disabled(&state, "orin-account-sign-in")?;
    assert_screen(app, &state, "orin-account-signed-out-1280")?;
    app.orin_account().choose_mode("create")?;
    app.orin_account()
        .type_into("orin-account-username", USERNAME)?;
    app.orin_account()
        .type_into("orin-account-password", PASSWORD)?;
    let state = app.wait_for("create enabled", |state| {
        control_enabled(state, "orin-account-create") == Some(true)
    })?;
    assert_private(&state)?;
    assert_screen(app, &state, "orin-account-create-1280")?;
    app.orin_account().press("create")?;
    let state = app
        .orin_account()
        .wait_until("recovery_code", "saved-code")?;
    ensure!(service.has_account(USERNAME), "the account was made");
    // The stand-in's codes come in the same order every run, so the capture is the same too.
    assert_screen(app, &state, "orin-account-code-1280")?;
    Ok(())
}

/// Create, save the code, sign out, sign in again: the card at each step as reviewed.
pub fn create_save_the_code_sign_out_and_in() -> Result<()> {
    let service = FakeService::start();
    let mut app = app_with(&service, WIDE)?;
    create_the_account(&mut app, &service)?;
    app.orin_account().press("saved-code")?;
    let state = app.orin_account().wait_until("signed_in", "sign-out")?;
    ensure!(
        state["orin_account"]["code_shown"] == false,
        "the code is forgotten"
    );
    app.orin_account().press("sign-out")?;
    app.orin_account().signed_out_again()?;
    let state = sign_in(&mut app, PASSWORD)?;
    ensure!(
        state["orin_account"]["state"] == "signed_in",
        "{}",
        state["orin_account"]
    );
    let state = app.wait_for("the devices listed", |state| {
        state["orin_account"]["devices"] == 1
    })?;
    assert_screen(&mut app, &state, "orin-account-signed-in-1280")?;
    let menu = app.title_bar().open_account_menu()?;
    assert_enabled(&menu, "account-menu-sign-out")?;
    assert_enabled(&menu, "account-menu-orin")?;
    assert_control_absent(&menu, "account-menu-sign-in")?;
    shut_down_privately(app)
}

/// A wrong password is said in the card, then the right one signs in.
pub fn a_wrong_password_is_said_then_the_right_one_signs_in() -> Result<()> {
    let service = FakeService::start();
    service.add_account(USERNAME, PASSWORD);
    let mut app = app_with(&service, WIDE)?;
    app.orin_account().open_signed_out()?;
    sign_in(&mut app, "not the password")?;
    let state = app.wait_for("the refusal drawn", |state| {
        notice(state) == Some("wrong_credentials")
    })?;
    assert_screen(&mut app, &state, "orin-account-wrong-password-1280")?;
    app.orin_account()
        .replace_in("orin-account-password", PASSWORD)?;
    app.orin_account().press("sign-in")?;
    app.orin_account().wait_until("signed_in", "sign-out")?;
    shut_down_privately(app)
}

/// Forgot password: the code and a new password sign in, and a new code is shown.
pub fn recovering_with_the_code_signs_in_with_a_new_password() -> Result<()> {
    let service = FakeService::start();
    let code = service.add_account(USERNAME, PASSWORD);
    let mut app = app_with(&service, WIDE)?;
    app.orin_account().open_signed_out()?;
    app.orin_account().press("forgot")?;
    app.orin_account()
        .type_into("orin-account-username", USERNAME)?;
    app.orin_account().type_into("orin-account-code", &code)?;
    app.orin_account()
        .type_into("orin-account-new-password", NEW_PASSWORD)?;
    let state = app.wait_for("recover enabled", |state| {
        control_enabled(state, "orin-account-recover") == Some(true)
    })?;
    assert_screen(&mut app, &state, "orin-account-recover-1280")?;
    app.orin_account().press("recover")?;
    app.orin_account()
        .wait_until("recovery_code", "saved-code")?;
    ensure!(
        service.recovery_code(USERNAME) != Some(code),
        "the code was replaced"
    );
    shut_down_privately(app)
}

/// Without a service the card says so, and the rest of Orin is not blocked.
pub fn an_unreachable_service_is_said_in_the_card() -> Result<()> {
    let mut app = AppDriver::start()?;
    app.resize(WIDE.0, WIDE.1)?;
    app.workspace().wait_loaded()?;
    app.orin_account().open_signed_out()?;
    sign_in(&mut app, PASSWORD)?;
    let state = app.wait_for("the unreachable sentence", |state| {
        notice(state) == Some("unreachable")
    })?;
    assert_enabled(&state, "orin-account-sign-in")?;
    assert_screen(&mut app, &state, "orin-account-unreachable-1280")?;
    app.click("settings-close")?;
    app.wait_for("back to the regions", |state| state["page"].is_null())?;
    app.shutdown()
}

/// Delete account asks for the password in place and deletes it on the service.
pub fn deleting_the_account_asks_for_the_password() -> Result<()> {
    let service = FakeService::start();
    service.add_account(USERNAME, PASSWORD);
    let mut app = app_with(&service, WIDE)?;
    app.orin_account().open_signed_out()?;
    sign_in(&mut app, PASSWORD)?;
    app.orin_account().wait_until("signed_in", "delete")?;
    app.orin_account().press("delete")?;
    let state = app.wait_for("the delete panel", |state| {
        has_control(state, "orin-account-delete-confirm")
    })?;
    assert_disabled(&state, "orin-account-delete-confirm")?;
    app.orin_account()
        .type_into("orin-account-delete-password", PASSWORD)?;
    let state = app.wait_for("delete enabled", |state| {
        control_enabled(state, "orin-account-delete-confirm") == Some(true)
    })?;
    assert_screen(&mut app, &state, "orin-account-delete-1280")?;
    app.orin_account().press("delete-confirm")?;
    app.orin_account().signed_out_again()?;
    ensure!(
        !service.has_account(USERNAME),
        "the account is gone from the service"
    );
    shut_down_privately(app)
}

/// The signed-out card in the light theme and at the narrowest width.
pub fn the_card_is_drawn_light_and_narrow() -> Result<()> {
    let service = FakeService::start();
    let mut app = app_with(&service, NARROW)?;
    let state = app.orin_account().open_offer()?;
    assert_control_absent(&state, "orin-account-username")?;
    assert_screen(&mut app, &state, "orin-account-offer-1000")?;
    let state = app.orin_account().open_sign_in_form()?;
    assert_screen(&mut app, &state, "orin-account-signed-out-1000")?;
    app.resize(WIDE.0, WIDE.1)?;
    app.click("settings-section-appearance")?;
    app.settings().choose_theme("light")?;
    app.click("settings-section-accounts")?;
    let state = app.wait_for("the card in the light theme", |state| {
        state["settings_page"] == "accounts" && has_control(state, "orin-account-sign-in")
    })?;
    assert_screen(&mut app, &state, "orin-account-signed-out-light-1280")?;
    app.shutdown()
}

/// A whole run without an account asks the service nothing: the start-up, the menu, the card opened
/// twice with its form, and time for anything late.
pub fn a_run_without_an_account_asks_nothing() -> Result<()> {
    let service = FakeService::start();
    let mut app = app_with(&service, WIDE)?;
    app.orin_account().open_signed_out()?;
    app.click("settings-section-appearance")?;
    app.click("settings-section-accounts")?;
    app.title_bar().open_account_menu()?;
    app.press("escape")?;
    std::thread::sleep(std::time::Duration::from_secs(3));
    app.shutdown()?;
    ensure!(
        service.requests() == 0,
        "{} requests reached the service",
        service.requests()
    );
    Ok(())
}
