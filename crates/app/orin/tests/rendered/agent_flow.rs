/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/11 17:45:42.007815
+ Revised: 	2026/12/23 19:16:35.576949
*/

//! Scenarios of an agent session in the window: starting one, its turn, its changes and the list.
//! The agent is the offline fixture, so no model or account is used.

use super::driver::AppDriver;
use anyhow::{Context, Result, ensure};
use serde_json::Value;

mod carry;
mod changes;
mod commands;
mod conflicts;
mod focus_view;
mod grouping;
mod history;
mod images;
mod last_message;
mod list;
mod live;
mod long_names;
mod mentions;
mod meter;
mod mission;
mod one_change;
mod orin;
mod picker;
mod pinned;
mod projects;
mod queue;
mod rename;
mod reopen;
mod restore;
mod save_before_send;
mod send_key;
mod times;
mod turn;
mod unread;
pub use carry::a_conversation_carries_over_to_another_engine;
pub use changes::{
    accept_and_reject_a_changed_file, each_agent_has_its_own_changes, open_edits_a_changed_file,
    review_changes, shortcuts_switch_between_changes_and_files,
};
pub use commands::slash_commands_menu;
pub use conflicts::conflicts_are_sent_to_a_new_agent;
pub use focus_view::the_focus_view_folds_a_turns_steps;
pub use grouping::{agents_grouped, an_answered_agent_moves_back, shortcuts_select_rows_as_listed};
pub use history::past_sessions_are_listed_filtered_and_reopened;
pub use images::images_go_with_a_message;
pub use last_message::the_last_message_takes_the_keyboard;
pub use list::agent_list;
pub(crate) use list::start_another;
pub use live::a_live_claude_code_session_takes_every_feature;
pub use long_names::a_long_task_and_model_end_with_an_ellipsis;
pub use mentions::{mentions_menu_and_setting, open_file_goes_with_a_message};
pub use meter::context_meter_beside_send;
pub use mission::mission_control;
pub use one_change::{
    an_unsaved_tab_holds_off_rejecting_one_change, reject_one_change_keeps_the_others,
};
pub use orin::orin_and_its_grouped_models;
pub(crate) use orin::{CLAUDE_DEEP, models_read, two_engines};
pub use picker::*;
pub use pinned::a_long_reply_keeps_its_message_pinned;
pub use projects::agents_go_on_in_a_project_not_shown;
pub use queue::queued_message_goes_out_when_the_turn_ends;
pub use rename::a_session_is_renamed_from_its_row_menu;
pub use reopen::a_closed_session_reopens_with_its_conversation;
pub use restore::open_sessions_come_back_after_a_restart;
pub use save_before_send::an_unsaved_file_is_saved_before_a_message_goes;
pub use send_key::ctrl_enter_sends_when_chosen;
pub use times::message_times_can_be_hidden;
pub use turn::run;
pub use unread::sessions_with_news_are_marked_unread;

pub(crate) fn session(state: &Value) -> Option<&Value> {
    state["agent_sessions"].as_array()?.first()
}

/// Whether Changes shows the fixture's diff. The review reads it in the background, so a capture
/// taken before it arrives records "Loading…" (or the Files tab) one run and the diff the next.
pub(super) fn diff_shown(state: &Value) -> bool {
    state["changes"]["diff_text"]
        .as_str()
        .is_some_and(|diff| diff.contains("Created with Orin"))
}

/// The same for the fixture's two edits of one file ("edit twice").
pub(super) fn both_in_diff(state: &Value) -> bool {
    state["changes"]["diff_text"]
        .as_str()
        .is_some_and(|diff| diff.contains("// second change"))
}

/// The empty column's own launch button starts the agent, like the one in the header.
pub(super) fn start_the_agent(app: &mut AppDriver) -> Result<()> {
    let state = app.wait_for("agent launchers", |state| has(state, "start-orin"))?;
    ensure!(
        enabled(&state, "start-orin") == Some(true),
        "the installed agent's launch button is disabled"
    );
    ensure!(
        !has(&state, "agent-send") && !has(&state, "agent-cancel"),
        "there is no message box before a session starts"
    );
    app.click("start-orin")?;
    let state = app.wait_for("offline ACP fixture ready", |state| {
        session(state).is_some_and(|agent| agent["status"] == "Ready") && has(state, "agent-send")
    })?;
    ensure!(
        !has(&state, "start-orin"),
        "the launchers leave once a session is open"
    );
    // An idle agent offers Send (disabled until there is text) and nothing to stop.
    ensure!(
        enabled(&state, "agent-send") == Some(false) && !has(&state, "agent-cancel"),
        "an idle agent shows a disabled Send and no Stop"
    );
    Ok(())
}

pub(crate) fn prompt(app: &mut AppDriver, text: &str) -> Result<()> {
    app.click("agent-prompt")?;
    app.window.type_text(text)?;
    // Typed characters arrive as window messages, apart from driver requests: wait until the
    // app has taken them in and enabled Send.
    app.wait_for("typed prompt", |state| {
        state["controls"].as_array().is_some_and(|controls| {
            controls
                .iter()
                .any(|control| control["id"] == "agent-send" && control["enabled"] == true)
        })
    })?;
    app.click("agent-send")
}

pub(crate) fn wait_permission(app: &mut AppDriver) -> Result<Value> {
    app.wait_for("streamed ACP permission request", |state| {
        session(state).is_some_and(|agent| {
            agent["status"] == "WaitingPermission"
                && agent["pending_permissions"]
                    .as_array()
                    .is_some_and(|requests| !requests.is_empty())
                && agent["messages"]
                    .to_string()
                    .contains("I can update src/main.rs.")
        })
    })
}

pub(crate) fn approve(app: &mut AppDriver) -> Result<()> {
    let state = app.state()?;
    let control = state["controls"]
        .as_array()
        .context("missing permission controls")?
        .iter()
        .filter_map(|control| control["id"].as_str())
        .find(|id| id.contains("permission") && id.ends_with("allow-once"))
        .context("the actual permission approval button was not rendered")?
        .to_owned();
    app.click(&control)
}

pub(super) fn enabled(state: &Value, id: &str) -> Option<bool> {
    state["controls"]
        .as_array()?
        .iter()
        .find(|control| control["id"] == id)?["enabled"]
        .as_bool()
}

pub(super) fn capture(app: &mut AppDriver, state: &Value, name: &str) -> Result<()> {
    super::assertions::assert_screen(app, state, name)
}
