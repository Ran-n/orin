// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 12:25:50.508494
//+ Revised: 	2026/11/26 10:09:43.272281
// -----------------------------------------------------------------------------

//! Checking for updates: the banner, Settings › Updates, and a check that hangs.

use super::*;
use crate::rendered::assertions::assert_disabled;

pub(super) fn open_updates(app: &mut AppDriver) -> Result<Value> {
    app.updates().open()
}

pub(super) use crate::rendered::{pages::updates::status, state::control_enabled};

/// A release build offered the next version by `server`, at the narrow size, on Settings ›
/// Updates.
fn updates_page(server: &FixtureServer) -> Result<(AppDriver, Value)> {
    let mut app = AppDriver::start_with(release_options(server)?)?;
    app.resize(1000, 680)?;
    let state = app.updates().open()?;
    Ok((app, state))
}

/// As [`updates_page`], once Check now has brought the offer.
fn offered_update(server: &FixtureServer) -> Result<(AppDriver, Value)> {
    let (mut app, _) = updates_page(server)?;
    app.updates().check_now()?;
    let state = app.updates().wait_for_offer(&next_version())?;
    Ok((app, state))
}

/// The test driver never checks by itself: the page says so and nothing is asked.
pub fn nothing_is_checked_until_asked() -> Result<()> {
    let server = release_server(b"not used".to_vec());
    let (mut app, state) = updates_page(&server)?;
    ensure!(status(&state) == "Not checked yet.", "{}", state["update"]);
    ensure!(
        server.total_requests() == 0,
        "the test driver never checks by itself"
    );
    app.shutdown()
}

/// Check now offers the next version in the banner, asking GitLab alongside GitHub.
pub fn check_now_offers_the_update_in_a_banner() -> Result<()> {
    let server = release_server(b"not used".to_vec());
    let (mut app, state) = offered_update(&server)?;
    let next = next_version();
    ensure!(
        status(&state).starts_with(&format!("Orin {next} is available (checked ")),
        "{}",
        status(&state)
    );
    ensure!(
        server.requests("/gitlab") >= 1,
        "GitLab is asked alongside GitHub"
    );
    let capture = app.capture_settled()?;
    pixels::assert_real_pixels(&capture)?;
    pixels::assert_visible_controls(&capture, &state)?;
    app.shutdown()
}

/// Settings › Updates with an offer, drawn as reviewed in `theme`.
pub fn the_updates_page_is_drawn_in(theme: &str) -> Result<()> {
    let server = release_server(b"not used".to_vec());
    let (mut app, _) = offered_update(&server)?;
    app.settings().section("appearance")?;
    app.settings().choose_theme(theme)?;
    let state = app.settings().section("updates")?;
    let capture = app.capture_settled()?;
    pixels::assert_visible_controls(&capture, &state)?;
    snapshots::assert_snapshot(&format!("settings-updates-{theme}-1000"), &capture)?;
    app.shutdown()
}

/// Skip this version hides the banner, is saved, and keeps later checks quiet.
pub fn a_skipped_version_stays_quiet() -> Result<()> {
    let server = release_server(b"not used".to_vec());
    let (mut app, _) = offered_update(&server)?;
    let next = next_version();
    app.updates().skip()?;
    app.wait_for_saved("skipped version", |saved| {
        saved["updates"]["skipped_version"] == next.as_str()
    })?;
    app.updates().check_now()?;
    let state = app.updates().wait_for_status("you chose to skip it")?;
    ensure!(
        state["update"]["banner"] == false,
        "a skipped version stays quiet"
    );
    app.shutdown()
}

/// GitHub refusing (a rate limit) falls back to GitLab, which brings the offer.
pub fn github_refusing_falls_back_to_gitlab() -> Result<()> {
    let server = release_server(b"not used".to_vec());
    server.route("/github", Reply::status(403));
    let (mut app, _) = updates_page(&server)?;
    app.updates().check_now()?;
    app.updates().wait_for_offer(&next_version())?;
    ensure!(server.requests("/gitlab") == 1, "GitLab answered");
    app.shutdown()
}

/// Switching automatic checks off is saved. (The window never checks on its own under the test
/// driver, so whether a timer still asks is for the update bar's own tests.)
pub fn switching_checks_off_is_saved() -> Result<()> {
    let server = release_server(b"not used".to_vec());
    let (mut app, _) = offered_update(&server)?;
    app.updates().toggle_automatic_checks()?;
    app.wait_for_saved("checks off", |saved| {
        saved["updates"]["check_automatically"] == false
    })?;
    app.shutdown()
}

/// Without a release target, the page says the build is from source and its controls are off.
pub fn source_build_has_no_update_controls() -> Result<()> {
    let mut app = AppDriver::start()?;
    let state = open_updates(&mut app)?;
    ensure!(
        status(&state).contains("built from source"),
        "{}",
        status(&state)
    );
    assert_disabled(&state, "update-check-now")?;
    assert_disabled(&state, "update-auto")?;
    let capture = app.capture_settled()?;
    pixels::assert_visible_controls(&capture, &state)?;
    app.shutdown()
}

/// Quitting while a check hangs still exits promptly: a check only reads, so it is abandoned.
pub fn quit_during_a_hanging_check() -> Result<()> {
    let server = FixtureServer::start(vec![("/github", Reply::hang()), ("/gitlab", Reply::hang())]);
    let mut app = AppDriver::start_with(release_options(&server)?)?;
    open_updates(&mut app)?;
    app.click("update-check-now")?;
    app.wait_for("checking", |state| state["update"]["checking"] == true)?;
    app.shutdown()
}
