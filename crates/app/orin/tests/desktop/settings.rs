/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/18 20:07:35.278395
+ Revised: 	2026/12/24 13:44:42.153104
*/

//! The rendered flows of the Welcome and Settings pages as test entries: Recent folders and
//! closing a project, the appearance and the layout reset, Accounts, and About. Each drives the
//! real app through `rendered`.

use super::rendered::{
    self,
    state::{NARROW, WIDE},
};
use anyhow::Result;

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn the_welcome_page_is_drawn_wide() -> Result<()> {
    rendered::welcome_flow::the_welcome_page_is_drawn_at(WIDE)
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn the_welcome_page_is_drawn_narrow() -> Result<()> {
    rendered::welcome_flow::the_welcome_page_is_drawn_at(NARROW)
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn welcome_offers_first_steps_and_recent_folders() -> Result<()> {
    rendered::welcome_flow::welcome_offers_first_steps_and_recent_folders()
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn a_recent_folder_can_be_forgotten() -> Result<()> {
    rendered::welcome_flow::a_recent_folder_can_be_forgotten()
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn a_recent_folder_opens_first_in_the_list_with_its_shell() -> Result<()> {
    rendered::welcome_flow::a_recent_folder_opens_first_in_the_list_with_its_shell()
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn the_project_menu_stays_usable_while_the_shell_runs() -> Result<()> {
    rendered::welcome_flow::the_project_menu_stays_usable_while_the_shell_runs()
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn home_closes_the_project_and_its_shell() -> Result<()> {
    rendered::welcome_flow::home_closes_the_project_and_its_shell()
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn a_project_closed_with_home_reopens_from_recent() -> Result<()> {
    rendered::welcome_flow::a_project_closed_with_home_reopens_from_recent()
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn close_folder_returns_to_recent_and_reopening_is_remembered() -> Result<()> {
    rendered::welcome_flow::close_folder_returns_to_recent_and_reopening_is_remembered()
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn gruvbox_dark_is_the_default_theme() -> Result<()> {
    rendered::settings_flow::gruvbox_dark_is_the_default_theme()
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn settings_appearance_is_drawn_wide() -> Result<()> {
    rendered::settings_flow::the_appearance_section_is_drawn_at(WIDE)
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn settings_appearance_is_drawn_narrow() -> Result<()> {
    rendered::settings_flow::the_appearance_section_is_drawn_at(NARROW)
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn the_light_theme_lights_the_window() -> Result<()> {
    rendered::settings_flow::the_light_theme_lights_the_window()
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn choosing_a_code_font_closes_the_list() -> Result<()> {
    rendered::settings_flow::choosing_a_code_font_closes_the_list()
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn reset_layout_restores_the_regions_and_keeps_the_look() -> Result<()> {
    rendered::settings_flow::reset_layout_restores_the_regions_and_keeps_the_look()
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn larger_text_grows_the_controls() -> Result<()> {
    rendered::settings_flow::larger_text_grows_the_controls()
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn the_appearance_is_remembered() -> Result<()> {
    rendered::settings_flow::the_appearance_is_remembered()
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn settings_about_shows_who_makes_orin_and_its_log() -> Result<()> {
    rendered::settings_flow::settings_about_shows_who_makes_orin_and_its_log()
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn settings_about_is_drawn_wide() -> Result<()> {
    rendered::settings_flow::settings_about_is_drawn_at(WIDE)
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn settings_about_is_drawn_narrow() -> Result<()> {
    rendered::settings_flow::settings_about_is_drawn_at(NARROW)
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn each_agent_shows_its_sign_in() -> Result<()> {
    rendered::accounts_flow::each_agent_shows_its_sign_in()
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn sign_in_is_offered_only_for_an_installed_agent() -> Result<()> {
    rendered::accounts_flow::sign_in_is_offered_only_for_an_installed_agent()
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn a_missing_agent_offers_its_installation_guide() -> Result<()> {
    rendered::accounts_flow::a_missing_agent_offers_its_installation_guide()
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn the_accounts_page_is_drawn_wide() -> Result<()> {
    rendered::accounts_flow::the_accounts_page_is_drawn_at(WIDE)
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn the_accounts_page_is_drawn_narrow() -> Result<()> {
    rendered::accounts_flow::the_accounts_page_is_drawn_at(NARROW)
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn signing_in_runs_the_agent_login_in_the_terminal() -> Result<()> {
    rendered::accounts_flow::signing_in_runs_the_login_in_the_terminal()
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn the_launch_settings_are_drawn() -> Result<()> {
    rendered::launch_flow::the_launch_settings_are_drawn()
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn signing_out_asks_then_runs_the_logout() -> Result<()> {
    rendered::accounts_flow::signing_out_asks_then_runs_the_logout()
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn orin_account_create_save_the_code_sign_out_and_in() -> Result<()> {
    rendered::orin_account_flow::create_save_the_code_sign_out_and_in()
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn orin_account_a_wrong_password_then_the_right_one() -> Result<()> {
    rendered::orin_account_flow::a_wrong_password_is_said_then_the_right_one_signs_in()
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn orin_account_recover_with_the_code() -> Result<()> {
    rendered::orin_account_flow::recovering_with_the_code_signs_in_with_a_new_password()
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn orin_account_unreachable() -> Result<()> {
    rendered::orin_account_flow::an_unreachable_service_is_said_in_the_card()
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn orin_account_delete() -> Result<()> {
    rendered::orin_account_flow::deleting_the_account_asks_for_the_password()
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn orin_account_card_light_and_narrow() -> Result<()> {
    rendered::orin_account_flow::the_card_is_drawn_light_and_narrow()
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn orin_account_a_run_without_an_account_asks_nothing() -> Result<()> {
    rendered::orin_account_flow::a_run_without_an_account_asks_nothing()
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn orin_account_a_sign_in_survives_a_restart() -> Result<()> {
    rendered::orin_account_restart::a_sign_in_survives_a_restart()
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn orin_account_picture_and_name() -> Result<()> {
    rendered::orin_account_profile::the_picture_and_name_show_everywhere_and_after_a_restart()
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn orin_account_preferences_sync() -> Result<()> {
    rendered::orin_account_sync::preferences_follow_the_account_both_ways_offline_and_off()
}

#[test]
#[ignore = "live: uses the real account service; set ORIN_LIVE_ACCOUNT=1"]
fn live_orin_account_every_flow() -> Result<()> {
    rendered::orin_account_live::the_live_service_takes_every_flow()
}
