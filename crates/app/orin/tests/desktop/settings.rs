// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 20:07:35.278395
//+ Revised: 	2026/11/18 20:07:35.278395
// -----------------------------------------------------------------------------

//! The rendered flows of the Welcome and Settings pages as test entries: Recent folders and
//! closing a project, the appearance and the layout reset, Accounts, and About. Each drives the
//! real app through `rendered`.

use super::rendered::{
    self,
    state::{NARROW, WIDE},
};
use anyhow::Result;

#[test]
#[ignore = "requires an interactive Windows desktop and native GPU rendering"]
fn the_welcome_page_is_drawn_wide() -> Result<()> {
    rendered::welcome_flow::the_welcome_page_is_drawn_at(WIDE)
}

#[test]
#[ignore = "requires an interactive Windows desktop and native GPU rendering"]
fn the_welcome_page_is_drawn_narrow() -> Result<()> {
    rendered::welcome_flow::the_welcome_page_is_drawn_at(NARROW)
}

#[test]
#[ignore = "requires an interactive Windows desktop and native GPU rendering"]
fn welcome_offers_first_steps_and_recent_folders() -> Result<()> {
    rendered::welcome_flow::welcome_offers_first_steps_and_recent_folders()
}

#[test]
#[ignore = "requires an interactive Windows desktop and native GPU rendering"]
fn a_recent_folder_can_be_forgotten() -> Result<()> {
    rendered::welcome_flow::a_recent_folder_can_be_forgotten()
}

#[test]
#[ignore = "requires an interactive Windows desktop and native GPU rendering"]
fn a_recent_folder_opens_first_in_the_list_with_its_shell() -> Result<()> {
    rendered::welcome_flow::a_recent_folder_opens_first_in_the_list_with_its_shell()
}

#[test]
#[ignore = "requires an interactive Windows desktop and native GPU rendering"]
fn the_project_menu_stays_usable_while_the_shell_runs() -> Result<()> {
    rendered::welcome_flow::the_project_menu_stays_usable_while_the_shell_runs()
}

#[test]
#[ignore = "requires an interactive Windows desktop and native GPU rendering"]
fn home_closes_the_project_and_its_shell() -> Result<()> {
    rendered::welcome_flow::home_closes_the_project_and_its_shell()
}

#[test]
#[ignore = "requires an interactive Windows desktop and native GPU rendering"]
fn a_project_closed_with_home_reopens_from_recent() -> Result<()> {
    rendered::welcome_flow::a_project_closed_with_home_reopens_from_recent()
}

#[test]
#[ignore = "requires an interactive Windows desktop and native GPU rendering"]
fn close_folder_returns_to_recent_and_reopening_is_remembered() -> Result<()> {
    rendered::welcome_flow::close_folder_returns_to_recent_and_reopening_is_remembered()
}

#[test]
#[ignore = "requires an interactive Windows desktop and native GPU rendering"]
fn gruvbox_dark_is_the_default_theme() -> Result<()> {
    rendered::settings_flow::gruvbox_dark_is_the_default_theme()
}

#[test]
#[ignore = "requires an interactive Windows desktop and native GPU rendering"]
fn settings_appearance_is_drawn_wide() -> Result<()> {
    rendered::settings_flow::the_appearance_section_is_drawn_at(WIDE)
}

#[test]
#[ignore = "requires an interactive Windows desktop and native GPU rendering"]
fn settings_appearance_is_drawn_narrow() -> Result<()> {
    rendered::settings_flow::the_appearance_section_is_drawn_at(NARROW)
}

#[test]
#[ignore = "requires an interactive Windows desktop and native GPU rendering"]
fn the_light_theme_lights_the_window() -> Result<()> {
    rendered::settings_flow::the_light_theme_lights_the_window()
}

#[test]
#[ignore = "requires an interactive Windows desktop and native GPU rendering"]
fn choosing_a_code_font_closes_the_list() -> Result<()> {
    rendered::settings_flow::choosing_a_code_font_closes_the_list()
}

#[test]
#[ignore = "requires an interactive Windows desktop and native GPU rendering"]
fn reset_layout_restores_the_regions_and_keeps_the_look() -> Result<()> {
    rendered::settings_flow::reset_layout_restores_the_regions_and_keeps_the_look()
}

#[test]
#[ignore = "requires an interactive Windows desktop and native GPU rendering"]
fn larger_text_grows_the_controls() -> Result<()> {
    rendered::settings_flow::larger_text_grows_the_controls()
}

#[test]
#[ignore = "requires an interactive Windows desktop and native GPU rendering"]
fn the_appearance_is_remembered() -> Result<()> {
    rendered::settings_flow::the_appearance_is_remembered()
}

#[test]
#[ignore = "requires an interactive Windows desktop and native GPU rendering"]
fn settings_about_shows_who_makes_orin_and_its_log() -> Result<()> {
    rendered::settings_flow::settings_about_shows_who_makes_orin_and_its_log()
}

#[test]
#[ignore = "requires an interactive Windows desktop and native GPU rendering"]
fn settings_about_is_drawn_wide() -> Result<()> {
    rendered::settings_flow::settings_about_is_drawn_at(WIDE)
}

#[test]
#[ignore = "requires an interactive Windows desktop and native GPU rendering"]
fn settings_about_is_drawn_narrow() -> Result<()> {
    rendered::settings_flow::settings_about_is_drawn_at(NARROW)
}

#[test]
#[ignore = "requires an interactive Windows desktop and native GPU rendering"]
fn each_agent_shows_its_sign_in() -> Result<()> {
    rendered::accounts_flow::each_agent_shows_its_sign_in()
}

#[test]
#[ignore = "requires an interactive Windows desktop and native GPU rendering"]
fn sign_in_is_offered_only_for_an_installed_agent() -> Result<()> {
    rendered::accounts_flow::sign_in_is_offered_only_for_an_installed_agent()
}

#[test]
#[ignore = "requires an interactive Windows desktop and native GPU rendering"]
fn a_missing_agent_offers_its_installation_guide() -> Result<()> {
    rendered::accounts_flow::a_missing_agent_offers_its_installation_guide()
}

#[test]
#[ignore = "requires an interactive Windows desktop and native GPU rendering"]
fn the_accounts_page_is_drawn_wide() -> Result<()> {
    rendered::accounts_flow::the_accounts_page_is_drawn_at(WIDE)
}

#[test]
#[ignore = "requires an interactive Windows desktop and native GPU rendering"]
fn the_accounts_page_is_drawn_narrow() -> Result<()> {
    rendered::accounts_flow::the_accounts_page_is_drawn_at(NARROW)
}

#[test]
#[ignore = "requires an interactive Windows desktop and native GPU rendering"]
fn signing_in_runs_the_agent_login_in_the_terminal() -> Result<()> {
    rendered::accounts_flow::signing_in_runs_the_login_in_the_terminal()
}
