/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/11 15:13:22.358859
+ Revised: 	2026/12/27 03:58:21.458320
*/

//! The rendered UI suite's entry: one `#[test]` per scenario, all opt-in. The scenarios live in
//! `rendered/`, the driver that runs the real app in `rendered/driver.rs`.

#![cfg(feature = "desktop")]

// Not `rendered.rs` beside this file: Cargo would build that as a test target of its own.
#[path = "rendered/rendered.rs"]
mod rendered;

#[cfg(feature = "agent-fixture")]
#[path = "desktop/agents.rs"]
mod agents;

#[path = "desktop/languages.rs"]
mod languages;

#[cfg(windows)]
#[path = "desktop/real_input.rs"]
mod real_input;

#[cfg(windows)]
#[path = "desktop/resources.rs"]
mod resources;

#[path = "desktop/settings.rs"]
mod settings;

#[path = "desktop/updates.rs"]
mod updates;

#[path = "desktop/workspace.rs"]
mod workspace;

use anyhow::Result;

#[cfg(windows)]
#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn test_window_stays_off_the_screen_unless_asked_to_show() -> Result<()> {
    rendered::visibility::hidden_window_flow()
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn custom_agent_folder_is_used_and_can_be_removed() -> Result<()> {
    rendered::welcome_flow::custom_agent_folder_is_used_and_can_be_removed()
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn project_menu_opens_a_recent_folder_and_closes_it() -> Result<()> {
    rendered::project_menu_flow::project_menu_opens_a_recent_folder_and_closes_it()
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn account_menu_lists_agent_sign_ins_and_opens_accounts() -> Result<()> {
    rendered::workspace_flow::account_menu_lists_agent_sign_ins_and_opens_accounts()
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn a_document_opens_in_its_own_region_and_the_listing_stays() -> Result<()> {
    rendered::documents_flow::a_document_opens_in_its_own_region_and_the_listing_stays()
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn the_documents_resize_and_hide_apart_from_the_listing() -> Result<()> {
    rendered::documents_flow::the_documents_resize_and_hide_apart_from_the_listing()
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn closing_the_last_document_removes_its_region() -> Result<()> {
    rendered::documents_flow::closing_the_last_document_removes_its_region()
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn documents_are_drawn_beside_the_listing() -> Result<()> {
    rendered::documents_flow::documents_are_drawn_beside_the_listing()
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn the_listing_and_the_editor_share_the_hard_gruvbox_ground() -> Result<()> {
    rendered::settings_flow::the_listing_and_the_editor_share_the_hard_gruvbox_ground()
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn documents_keep_their_width_between_runs() -> Result<()> {
    rendered::documents_flow::documents_keep_their_width_between_runs()
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn large_diff_scrolls_to_its_last_line_and_keeps_its_colours() -> Result<()> {
    rendered::diff_flow::large_diff_scrolls_to_its_last_line_and_keeps_its_colours()
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn terminal_native_input_runs_a_command_and_stop_ends_the_shell() -> Result<()> {
    rendered::explorer_flow::terminal_native_input_runs_a_command_and_stop_ends_the_shell()
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn editor_native_input_saves_undoes_and_preserves_external_conflicts() -> Result<()> {
    rendered::editor_flow::run()
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn layout_resizes_hides_and_restores_between_runs() -> Result<()> {
    rendered::layout_flow::layout_resizes_hides_and_restores_between_runs()
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn workbench_layout_is_chosen_in_settings_and_arranged_like_vs_code() -> Result<()> {
    rendered::layout_flow::workbench_layout()
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn workbench_splits_the_editor_and_keeps_its_own_regions() -> Result<()> {
    rendered::layout_flow::workbench_editor_and_options()
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn regions_reorder_and_are_remembered() -> Result<()> {
    rendered::layout_flow::regions_reorder_and_are_remembered()
}

#[cfg(feature = "agent-fixture")]
#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn shortcuts_are_remapped_remembered_and_reset() -> Result<()> {
    rendered::keyboard_flow::shortcuts_are_remapped_remembered_and_reset()
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn opening_files_keeps_the_window_answering() -> Result<()> {
    rendered::highlight_flow::opening_files_keeps_the_window_answering()
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn selected_blank_lines_are_seen() -> Result<()> {
    rendered::selection_flow::selected_blank_lines_are_seen()
}
