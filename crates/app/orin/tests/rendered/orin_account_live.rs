// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/29 23:32:57.679839
//+ Revised: 	2026/11/30 00:15:50.125233
// -----------------------------------------------------------------------------

//! One run against the live account service, opt-in with `ORIN_LIVE_ACCOUNT=1`: a throw-away
//! account is created, its code saved, signed out and in again (a wrong password first), and
//! deleted, so nothing is left on the service. It never runs in a normal `--ignored` run.

use super::{
    driver::AppDriver,
    fixture::LaunchOptions,
    pages::orin_account::notice,
    state::{WIDE, control_enabled},
};
use anyhow::{Result, ensure};
use orin_account::endpoint::PRODUCTION;

const LIVE_ENV: &str = "ORIN_LIVE_ACCOUNT";
const PASSWORD: &str = "a throw-away password";

pub fn the_live_service_takes_every_flow() -> Result<()> {
    if std::env::var(LIVE_ENV).as_deref() != Ok("1") {
        eprintln!("SKIPPED: set {LIVE_ENV}=1 to use the live account service");
        return Ok(());
    }
    let username = format!("orinlive{}", std::process::id());
    let mut app = AppDriver::start_with(LaunchOptions {
        open_project: true,
        env: vec![("ORIN_ACCOUNT_SERVICE".into(), PRODUCTION.into())],
        ..LaunchOptions::default()
    })?;
    app.resize(WIDE.0, WIDE.1)?;
    app.workspace().wait_loaded()?;
    create(&mut app, &username)?;
    sign_in_again(&mut app, &username)?;
    delete(&mut app)?;
    app.shutdown()?;
    app.assert_log_file_keeps_private(&[PASSWORD, &username])
}

fn create(app: &mut AppDriver, username: &str) -> Result<()> {
    app.orin_account().open_signed_out()?;
    app.orin_account().choose_mode("create")?;
    app.orin_account()
        .type_into("orin-account-username", username)?;
    app.orin_account()
        .type_into("orin-account-password", PASSWORD)?;
    app.orin_account().press("create")?;
    app.orin_account()
        .wait_until("recovery_code", "saved-code")?;
    app.orin_account().press("saved-code")?;
    app.orin_account().wait_until("signed_in", "sign-out")?;
    Ok(())
}

fn sign_in_again(app: &mut AppDriver, username: &str) -> Result<()> {
    app.orin_account().press("sign-out")?;
    app.orin_account().signed_out_again()?;
    app.orin_account()
        .replace_in("orin-account-username", username)?;
    app.orin_account()
        .type_into("orin-account-password", "not the password")?;
    app.orin_account().press("sign-in")?;
    app.wait_for("the refusal", |state| {
        notice(state) == Some("wrong_credentials")
    })?;
    app.orin_account()
        .replace_in("orin-account-password", PASSWORD)?;
    app.orin_account().press("sign-in")?;
    let state = app.orin_account().wait_until("signed_in", "delete")?;
    ensure!(
        state["orin_account"]["devices"] == 1,
        "{}",
        state["orin_account"]
    );
    Ok(())
}

fn delete(app: &mut AppDriver) -> Result<()> {
    app.orin_account().press("delete")?;
    app.orin_account()
        .type_into("orin-account-delete-password", PASSWORD)?;
    app.wait_for("delete enabled", |state| {
        control_enabled(state, "orin-account-delete-confirm") == Some(true)
    })?;
    app.orin_account().press("delete-confirm")?;
    app.orin_account().signed_out_again()?;
    Ok(())
}
