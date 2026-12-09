// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/30 01:00:25.765721
//+ Revised: 	2026/11/30 03:59:37.168639
// -----------------------------------------------------------------------------

//! A sign-in survives a restart: signed in through the card, Orin quits and starts again in the
//! same scratch folder, finds its sign-in in the test driver's credential file (never the user's
//! store), names the account on its first frame and checks it once with the stand-in.

use super::{
    driver::AppDriver,
    fixture::{CREDENTIALS, LaunchOptions},
    state::WIDE,
};
use anyhow::{Result, ensure};
use orin_account::testing::FakeService;

const USERNAME: &str = "orin_keeper";
const PASSWORD: &str = "correct horse battery";

fn options(service: &FakeService) -> LaunchOptions {
    LaunchOptions {
        open_project: true,
        env: vec![("ORIN_ACCOUNT_SERVICE".into(), service.url().into())],
        ..LaunchOptions::default()
    }
}

pub fn a_sign_in_survives_a_restart() -> Result<()> {
    let service = FakeService::start();
    service.add_account(USERNAME, PASSWORD);
    let app = sign_in(&service)?;
    let before = service.requests();
    let mut app = app.restart_as(options(&service))?;
    app.resize(WIDE.0, WIDE.1)?;
    let state = app.wait_for("still signed in", |state| {
        state["orin_account"]["state"] == "signed_in"
            && state["orin_account"]["username"] == USERNAME
    })?;
    ensure!(
        state["orin_account"]["kept"] == true,
        "{}",
        state["orin_account"]
    );
    ensure!(
        app.scratch().join(CREDENTIALS).is_file(),
        "the sign-in was kept in the scratch folder"
    );
    app.wait_for("the start-up requests", |state| {
        state["orin_account"]["sync"] == "synced" && service.requests() >= before + 2
    })?;
    let routes = service.routes();
    ensure!(
        routes[before..] == ["GET /v1/account", "GET /v1/preferences"],
        "the start-up check and the preferences, not {:?}",
        &routes[before..]
    );
    app.shutdown()?;
    app.assert_log_file_keeps_private(&[PASSWORD, USERNAME])
}

/// The first run: sign in through the card, and wait until the settings name the account.
fn sign_in(service: &FakeService) -> Result<AppDriver> {
    let mut app = AppDriver::start_with(options(service))?;
    app.resize(WIDE.0, WIDE.1)?;
    app.workspace().wait_loaded()?;
    app.orin_account().open_signed_out()?;
    app.orin_account()
        .type_into("orin-account-username", USERNAME)?;
    app.orin_account()
        .type_into("orin-account-password", PASSWORD)?;
    app.orin_account().press("sign-in")?;
    app.wait_for("signed in with the devices listed", |state| {
        state["orin_account"]["state"] == "signed_in"
            && state["orin_account"]["devices"] == 1
            && state["orin_account"]["sync"] == "synced"
    })?;
    let saved = app.wait_for_saved("the name kept", |saved| {
        saved["account"]["username"] == USERNAME
    })?;
    ensure!(
        !saved.to_string().contains(PASSWORD),
        "the settings hold no secret"
    );
    Ok(app)
}
