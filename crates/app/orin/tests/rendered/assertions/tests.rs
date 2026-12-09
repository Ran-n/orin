// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 20:07:34.504232
//+ Revised: 	2026/11/29 23:28:05.173282
// -----------------------------------------------------------------------------

//! Checks that the control assertions fail for the states they exist to catch.

use super::*;
use serde_json::json;

fn window() -> Value {
    json!({"controls": [
        {"id": "open-settings", "enabled": true, "height": 28.0},
        {"id": "account-menu-sign-out", "enabled": false, "height": 24.0},
    ]})
}

#[test]
fn drawn_controls_pass_and_a_missing_one_is_named() {
    assert_controls_drawn(&window(), &["open-settings", "account-menu-sign-out"])
        .unwrap_or_else(|error| panic!("{error:#}"));
    let error = assert_controls_drawn(&window(), &["open-settings", "welcome-page"]).unwrap_err();
    assert!(error.to_string().contains("welcome-page"));
}

#[test]
fn an_absent_control_passes_only_when_not_drawn() {
    assert_control_absent(&window(), "welcome-page").unwrap_or_else(|error| panic!("{error:#}"));
    assert!(assert_control_absent(&window(), "open-settings").is_err());
}

#[test]
fn enabled_needs_a_drawn_usable_control() {
    assert_enabled(&window(), "open-settings").unwrap_or_else(|error| panic!("{error:#}"));
    assert!(assert_enabled(&window(), "account-menu-sign-out").is_err());
    assert!(assert_enabled(&window(), "welcome-page").is_err());
}

#[test]
fn disabled_needs_a_drawn_dimmed_control() {
    assert_disabled(&window(), "account-menu-sign-out").unwrap_or_else(|error| panic!("{error:#}"));
    assert!(assert_disabled(&window(), "open-settings").is_err());
    assert!(assert_disabled(&window(), "welcome-page").is_err());
}

#[test]
fn shorter_than_compares_the_drawn_height() {
    assert_shorter_than(&window(), "open-settings", 30.0)
        .unwrap_or_else(|error| panic!("{error:#}"));
    assert!(assert_shorter_than(&window(), "open-settings", 28.0).is_err());
    assert!(assert_shorter_than(&window(), "welcome-page", 30.0).is_err());
}
