// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 17:20:02.701739
//+ Revised: 	2026/11/18 20:07:43.591783
// -----------------------------------------------------------------------------

//! The rendered flows that drive an agent: the fixture stands in for Claude, so prompts,
//! permissions, reviews and layouts that show agents run without a real agent.

use super::rendered;
use anyhow::Result;

#[test]
#[ignore = "requires an interactive Windows desktop and native GPU rendering"]
fn structured_agent_native_prompt_permission_review_and_cancel() -> Result<()> {
    rendered::agent_flow::run()
}

#[test]
#[ignore = "requires an interactive Windows desktop and native GPU rendering"]
fn agent_model_picker_shows_its_chips_and_menu() -> Result<()> {
    rendered::agent_flow::model_picker()
}

#[test]
#[ignore = "requires an interactive Windows desktop and native GPU rendering"]
fn agent_list_rows_switch_and_close_sessions() -> Result<()> {
    rendered::agent_flow::agent_list()
}

#[test]
#[ignore = "requires an interactive Windows desktop and native GPU rendering"]
fn agents_are_grouped_by_what_they_need_from_you() -> Result<()> {
    rendered::agent_flow::agents_grouped()
}

#[test]
#[ignore = "requires an interactive Windows desktop and native GPU rendering"]
fn the_review_shows_what_the_selected_agent_changed() -> Result<()> {
    rendered::agent_flow::review_changes()
}

#[test]
#[ignore = "requires an interactive Windows desktop and native GPU rendering"]
fn mission_control_shows_every_agent_as_a_tile_and_answers_from_it() -> Result<()> {
    rendered::agent_flow::mission_control()
}

#[test]
#[ignore = "requires an interactive Windows desktop and native GPU rendering"]
fn workbench_opens_conversations_as_editor_tabs() -> Result<()> {
    rendered::layout_flow::workbench_conversation_tabs()
}

#[test]
#[ignore = "requires an interactive Windows desktop and native GPU rendering"]
fn agent_model_refused_by_the_agent_is_not_remembered() -> Result<()> {
    rendered::agent_flow::a_refused_model_is_not_remembered()
}

#[test]
#[ignore = "requires an interactive Windows desktop and native GPU rendering"]
fn agent_model_chosen_is_shown_and_remembered() -> Result<()> {
    rendered::agent_flow::a_chosen_model_is_remembered()
}

#[test]
#[ignore = "requires an interactive Windows desktop and native GPU rendering"]
fn agent_new_session_starts_with_the_remembered_model() -> Result<()> {
    rendered::agent_flow::a_new_session_starts_with_the_remembered_model()
}

#[test]
#[ignore = "requires an interactive Windows desktop and native GPU rendering"]
fn agent_ctrl_2_and_ctrl_j_select_rows_as_listed() -> Result<()> {
    rendered::agent_flow::shortcuts_select_rows_as_listed()
}

#[test]
#[ignore = "requires an interactive Windows desktop and native GPU rendering"]
fn an_answered_agent_moves_back_below_the_others() -> Result<()> {
    rendered::agent_flow::an_answered_agent_moves_back()
}

#[test]
#[ignore = "requires an interactive Windows desktop and native GPU rendering"]
fn review_open_edits_a_changed_file() -> Result<()> {
    rendered::agent_flow::open_edits_a_changed_file()
}

#[test]
#[ignore = "requires an interactive Windows desktop and native GPU rendering"]
fn review_changes_belong_to_the_selected_agent() -> Result<()> {
    rendered::agent_flow::each_agent_has_its_own_changes()
}

#[test]
#[ignore = "requires an interactive Windows desktop and native GPU rendering"]
fn review_shortcuts_switch_between_changes_and_files() -> Result<()> {
    rendered::agent_flow::shortcuts_switch_between_changes_and_files()
}
