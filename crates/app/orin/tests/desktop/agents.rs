/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/17 17:20:02.701739
+ Revised: 	2026/12/24 13:44:41.637522
*/

//! The rendered flows that drive an agent: the fixture stands in for Claude, so prompts,
//! permissions, reviews and layouts that show agents run without a real agent.

use super::rendered;
use anyhow::Result;

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn structured_agent_native_prompt_permission_review_and_cancel() -> Result<()> {
    rendered::agent_flow::run()
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn images_dropped_on_the_message_box_go_with_the_message() -> Result<()> {
    rendered::agent_flow::images_go_with_a_message()
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn a_message_sent_while_the_agent_works_is_queued_and_sent_after() -> Result<()> {
    rendered::agent_flow::queued_message_goes_out_when_the_turn_ends()
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn slash_in_the_message_box_offers_the_agents_commands() -> Result<()> {
    rendered::agent_flow::slash_commands_menu()
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn the_context_meter_shows_beside_send_past_half() -> Result<()> {
    rendered::agent_flow::context_meter_beside_send()
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn a_session_is_renamed_from_its_right_click_menu() -> Result<()> {
    rendered::agent_flow::a_session_is_renamed_from_its_row_menu()
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn sessions_with_news_you_havent_seen_are_marked_unread() -> Result<()> {
    rendered::agent_flow::sessions_with_news_are_marked_unread()
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn go_to_the_last_message_rings_the_last_reply() -> Result<()> {
    rendered::agent_flow::the_last_message_takes_the_keyboard()
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn ctrl_enter_sends_when_chosen_in_settings() -> Result<()> {
    rendered::agent_flow::ctrl_enter_sends_when_chosen()
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn a_long_reply_keeps_its_message_pinned_at_the_top() -> Result<()> {
    rendered::agent_flow::a_long_reply_keeps_its_message_pinned()
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn the_focus_view_folds_each_turns_steps() -> Result<()> {
    rendered::agent_flow::the_focus_view_folds_a_turns_steps()
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn message_times_are_hidden_when_switched_off() -> Result<()> {
    rendered::agent_flow::message_times_can_be_hidden()
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn an_unsaved_file_is_saved_before_the_message_goes() -> Result<()> {
    rendered::agent_flow::an_unsaved_file_is_saved_before_a_message_goes()
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn merge_conflicts_are_sent_to_a_new_agent() -> Result<()> {
    rendered::agent_flow::conflicts_are_sent_to_a_new_agent()
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn ctrl_shift_t_reopens_the_closed_session() -> Result<()> {
    rendered::agent_flow::a_closed_session_reopens_with_its_conversation()
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn the_history_button_lists_filters_and_reopens_past_sessions() -> Result<()> {
    rendered::agent_flow::past_sessions_are_listed_filtered_and_reopened()
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn open_sessions_come_back_after_a_restart() -> Result<()> {
    rendered::agent_flow::open_sessions_come_back_after_a_restart()
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn at_in_the_message_box_mentions_project_files() -> Result<()> {
    rendered::agent_flow::mentions_menu_and_setting()
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn the_open_file_and_its_selected_lines_go_with_a_message() -> Result<()> {
    rendered::agent_flow::open_file_goes_with_a_message()
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn agent_model_picker_shows_its_chips_and_menu() -> Result<()> {
    rendered::agent_flow::model_picker()
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn orin_starts_alone_and_its_model_menu_spans_every_engine() -> Result<()> {
    rendered::agent_flow::orin_and_its_grouped_models()
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn a_conversation_carries_over_when_another_engines_model_is_chosen() -> Result<()> {
    rendered::agent_flow::a_conversation_carries_over_to_another_engine()
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn quit_while_models_are_read_leaves_no_adapter() -> Result<()> {
    rendered::quit_flow::quit_while_models_are_read_leaves_no_adapter()
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn a_narrow_row_ends_its_long_task_and_model_with_an_ellipsis() -> Result<()> {
    rendered::agent_flow::a_long_task_and_model_end_with_an_ellipsis()
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn new_chat_opens_a_chat_with_orin_in_its_own_window() -> Result<()> {
    rendered::chat_flow::a_chat_opens_in_its_own_window()
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn closing_a_chat_window_ends_the_chat_and_the_next_opens_as_it_was_left() -> Result<()> {
    rendered::chat_flow::a_chat_window_ends_its_chat_and_the_next_opens_as_it_was_left()
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn agent_list_rows_switch_and_close_sessions() -> Result<()> {
    rendered::agent_flow::agent_list()
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn agents_are_grouped_by_what_they_need_from_you() -> Result<()> {
    rendered::agent_flow::agents_grouped()
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn the_review_shows_what_the_selected_agent_changed() -> Result<()> {
    rendered::agent_flow::review_changes()
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn mission_control_shows_every_agent_as_a_tile_and_answers_from_it() -> Result<()> {
    rendered::agent_flow::mission_control()
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn workbench_opens_conversations_as_editor_tabs() -> Result<()> {
    rendered::layout_flow::workbench_conversation_tabs()
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn agent_model_refused_by_the_agent_is_not_remembered() -> Result<()> {
    rendered::agent_flow::a_refused_model_is_not_remembered()
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn agent_model_chosen_is_shown_and_remembered() -> Result<()> {
    rendered::agent_flow::a_chosen_model_is_remembered()
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn agent_new_session_starts_with_the_remembered_model() -> Result<()> {
    rendered::agent_flow::a_new_session_starts_with_the_remembered_model()
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn agent_ctrl_2_and_ctrl_j_select_rows_as_listed() -> Result<()> {
    rendered::agent_flow::shortcuts_select_rows_as_listed()
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn an_answered_agent_moves_back_below_the_others() -> Result<()> {
    rendered::agent_flow::an_answered_agent_moves_back()
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn review_open_edits_a_changed_file() -> Result<()> {
    rendered::agent_flow::open_edits_a_changed_file()
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn review_accept_stages_and_reject_undoes_a_changed_file() -> Result<()> {
    rendered::agent_flow::accept_and_reject_a_changed_file()
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn review_rejecting_one_change_keeps_the_agents_others() -> Result<()> {
    rendered::agent_flow::reject_one_change_keeps_the_others()
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn review_an_unsaved_tab_holds_off_rejecting_one_change() -> Result<()> {
    rendered::agent_flow::an_unsaved_tab_holds_off_rejecting_one_change()
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn review_changes_belong_to_the_selected_agent() -> Result<()> {
    rendered::agent_flow::each_agent_has_its_own_changes()
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn review_shortcuts_switch_between_changes_and_files() -> Result<()> {
    rendered::agent_flow::shortcuts_switch_between_changes_and_files()
}

#[test]
#[ignore = "live: uses your Claude Code sign-in and sends real prompts; set ORIN_LIVE_AGENT=claude"]
fn live_claude_code_session_takes_every_feature() -> Result<()> {
    rendered::agent_flow::a_live_claude_code_session_takes_every_feature()
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn agents_go_on_in_a_project_that_is_not_shown() -> Result<()> {
    rendered::agent_flow::agents_go_on_in_a_project_not_shown()
}
