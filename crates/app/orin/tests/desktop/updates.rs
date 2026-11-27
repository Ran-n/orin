// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 17:01:51.329901
//+ Revised: 	2026/11/26 06:01:29.258495
// -----------------------------------------------------------------------------

//! The rendered update flows as test entries: the banner and Settings, the checks, the install and
//! its restart, the refusals, and the interrupted downloads. Each drives the real app through
//! `rendered::update_flow`.

use super::rendered;
use anyhow::Result;

#[test]
#[ignore = "requires an interactive Windows desktop and native GPU rendering"]
fn update_check_now_offers_the_update_in_a_banner() -> Result<()> {
    rendered::update_flow::check_now_offers_the_update_in_a_banner()
}

#[test]
#[ignore = "requires an interactive Windows desktop and native GPU rendering"]
fn update_settings_for_a_source_build() -> Result<()> {
    rendered::update_flow::source_build_has_no_update_controls()
}

#[test]
#[ignore = "requires an interactive Windows desktop and native GPU rendering"]
fn update_check_in_flight_does_not_hold_up_quitting() -> Result<()> {
    rendered::update_flow::quit_during_a_hanging_check()
}

#[test]
#[ignore = "requires an interactive Windows desktop and native GPU rendering"]
fn update_install_restarts_into_same_project() -> Result<()> {
    rendered::update_flow::install_restarts_into_same_project()
}

#[test]
#[ignore = "requires an interactive Windows desktop and native GPU rendering"]
fn update_of_an_installed_copy_corrects_the_version_windows_shows() -> Result<()> {
    rendered::update_flow::installed_copy_shows_its_new_version()
}

#[test]
#[ignore = "requires an interactive Windows desktop and native GPU rendering"]
fn update_signed_by_someone_else_is_refused() -> Result<()> {
    rendered::update_flow::wrong_signature_is_refused()
}

#[test]
#[ignore = "requires an interactive Windows desktop and native GPU rendering"]
fn update_with_a_wrong_checksum_is_refused() -> Result<()> {
    rendered::update_flow::wrong_checksum_is_refused()
}

#[test]
#[ignore = "requires an interactive Windows desktop and native GPU rendering"]
fn update_waits_for_unsaved_edits_then_restarts() -> Result<()> {
    rendered::update_flow::unsaved_edits_hold_the_restart()
}

#[test]
#[ignore = "requires an interactive Windows desktop and native GPU rendering"]
fn update_quit_mid_download_leaves_no_file() -> Result<()> {
    rendered::update_flow::quit_mid_download_leaves_nothing()
}

#[test]
#[ignore = "requires an interactive Windows desktop and native GPU rendering"]
fn update_cancel_mid_download_leaves_no_file() -> Result<()> {
    rendered::update_flow::cancel_mid_download_leaves_nothing()
}

#[test]
#[ignore = "requires an interactive Windows desktop and native GPU rendering"]
fn update_is_not_checked_until_asked() -> Result<()> {
    rendered::update_flow::nothing_is_checked_until_asked()
}

#[test]
#[ignore = "requires an interactive Windows desktop and native GPU rendering"]
fn update_settings_are_drawn_in_gruvbox_dark() -> Result<()> {
    rendered::update_flow::the_updates_page_is_drawn_in("gruvbox_dark")
}

#[test]
#[ignore = "requires an interactive Windows desktop and native GPU rendering"]
fn update_settings_are_drawn_in_gruvbox_light() -> Result<()> {
    rendered::update_flow::the_updates_page_is_drawn_in("gruvbox_light")
}

#[test]
#[ignore = "requires an interactive Windows desktop and native GPU rendering"]
fn update_settings_are_drawn_in_dark() -> Result<()> {
    rendered::update_flow::the_updates_page_is_drawn_in("dark")
}

#[test]
#[ignore = "requires an interactive Windows desktop and native GPU rendering"]
fn update_settings_are_drawn_in_light() -> Result<()> {
    rendered::update_flow::the_updates_page_is_drawn_in("light")
}

#[test]
#[ignore = "requires an interactive Windows desktop and native GPU rendering"]
fn update_skipped_version_stays_quiet() -> Result<()> {
    rendered::update_flow::a_skipped_version_stays_quiet()
}

#[test]
#[ignore = "requires an interactive Windows desktop and native GPU rendering"]
fn update_check_falls_back_to_gitlab_when_github_refuses() -> Result<()> {
    rendered::update_flow::github_refusing_falls_back_to_gitlab()
}

#[test]
#[ignore = "requires an interactive Windows desktop and native GPU rendering"]
fn update_automatic_checks_switched_off_are_saved() -> Result<()> {
    rendered::update_flow::switching_checks_off_is_saved()
}
