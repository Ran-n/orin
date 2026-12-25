/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/18 20:07:34.649856
+ Revised: 	2026/12/24 13:44:42.726177
*/

//! The rendered flows of an open project as test entries: the workspace's regions and controls,
//! Files and the open file's views, the editor's keys, and the Markdown preview. Each drives the
//! real app through `rendered`.

use super::rendered::{
    self,
    state::{NARROW, WIDE},
};
use anyhow::Result;

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn project_workspace_is_drawn_wide() -> Result<()> {
    rendered::workspace_flow::workspace_is_drawn_at(WIDE)
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn project_workspace_is_drawn_narrow() -> Result<()> {
    rendered::workspace_flow::workspace_is_drawn_at(NARROW)
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn the_shell_waits_in_the_closed_drawer() -> Result<()> {
    rendered::workspace_flow::the_shell_waits_in_the_closed_drawer()
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn quit_while_the_shell_starts_exits_promptly() -> Result<()> {
    rendered::quit_flow::quit_while_the_shell_starts_exits_promptly()
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn a_restart_keeps_where_the_file_and_the_tree_are_scrolled() -> Result<()> {
    rendered::places_flow::a_restart_keeps_where_the_file_and_the_tree_are_scrolled()
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn a_restart_keeps_the_places_in_workbench() -> Result<()> {
    rendered::places_flow::a_restart_keeps_the_places_in_workbench()
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn a_link_is_ringed_and_opened_from_the_keyboard() -> Result<()> {
    rendered::link_flow::a_link_is_ringed_and_opened_from_the_keyboard()
}

#[cfg(windows)]
#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn the_window_opens_on_the_monitor_it_was_left_on() -> Result<()> {
    rendered::placement_flow::the_window_opens_on_the_monitor_it_was_left_on()
}

#[cfg(windows)]
#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn the_session_end_saves_and_exits() -> Result<()> {
    rendered::session_end_flow::the_session_end_saves_and_exits()
}

#[cfg(windows)]
#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn unsaved_edits_hold_the_session_back() -> Result<()> {
    rendered::session_end_flow::unsaved_edits_hold_the_session_back()
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn git_status_marks_the_branch_and_the_files() -> Result<()> {
    rendered::workspace_flow::git_status_marks_the_branch_and_the_files()
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn the_workspace_offers_its_controls() -> Result<()> {
    rendered::workspace_flow::the_workspace_offers_its_controls()
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn unavailable_agents_are_disabled_and_set_up_is_offered() -> Result<()> {
    rendered::workspace_flow::unavailable_agents_are_disabled_and_set_up_is_offered()
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn file_icons_are_coloured_by_kind_wide() -> Result<()> {
    rendered::workspace_flow::file_icons_are_coloured_by_kind_at(WIDE)
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn file_icons_are_coloured_by_kind_narrow() -> Result<()> {
    rendered::workspace_flow::file_icons_are_coloured_by_kind_at(NARROW)
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn an_opened_well_known_folder_keeps_its_colour() -> Result<()> {
    rendered::workspace_flow::an_opened_well_known_folder_keeps_its_colour()
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn the_title_bar_toggle_hides_and_shows_the_review() -> Result<()> {
    rendered::workspace_flow::the_title_bar_toggle_hides_and_shows_the_review()
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn a_region_toggle_leaves_the_settings_page() -> Result<()> {
    rendered::workspace_flow::a_region_toggle_leaves_the_settings_page()
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn a_clicked_file_cycles_its_diff_views_wide() -> Result<()> {
    rendered::explorer_flow::a_clicked_file_cycles_its_diff_views_at(WIDE)
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn a_clicked_file_cycles_its_diff_views_narrow() -> Result<()> {
    rendered::explorer_flow::a_clicked_file_cycles_its_diff_views_at(NARROW)
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn the_editor_tab_closes_the_file() -> Result<()> {
    rendered::explorer_flow::the_editor_tab_closes_the_file()
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn editor_programmer_keys_close_pairs_comment_and_move_lines() -> Result<()> {
    rendered::editor_flow::programmer_keys()
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn editor_find_bar_counts_matches_and_closes() -> Result<()> {
    rendered::editor_flow::find_bar_counts_matches_and_closes()
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn editor_ctrl_s_saves_the_edits() -> Result<()> {
    rendered::editor_flow::ctrl_s_saves_the_edits()
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn a_source_file_has_no_markdown_preview_button() -> Result<()> {
    rendered::markdown_flow::a_source_file_has_no_preview_button()
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn a_markdown_file_opens_as_source_with_a_preview_button() -> Result<()> {
    rendered::markdown_flow::a_markdown_file_opens_as_source_with_a_preview_button()
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn the_markdown_preview_renders_the_markdown() -> Result<()> {
    rendered::markdown_flow::the_preview_renders_the_markdown()
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn the_markdown_preview_is_drawn_wide() -> Result<()> {
    rendered::markdown_flow::the_preview_is_drawn_at(WIDE)
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn the_markdown_preview_is_drawn_narrow() -> Result<()> {
    rendered::markdown_flow::the_preview_is_drawn_at(NARROW)
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn the_markdown_preview_follows_the_theme() -> Result<()> {
    rendered::markdown_flow::the_preview_follows_the_theme()
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn the_markdown_preview_choice_is_remembered() -> Result<()> {
    rendered::markdown_flow::the_preview_choice_is_remembered()
}
