/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 16:35:20.148605
+ Revised: 	2026/12/02 16:35:20.148605
*/

//! Settings › Agents in the synced document: its choices round-trip, a document from an Orin
//! without them (or with fewer) leaves this computer's, and a newer Orin's choice survives a save.

use super::{System, apply, compose, from_settings, merge};
use orin_settings::{ContextFrom, HistoryAge, WorkspaceSettings};
use serde_json::json;

/// This computer's settings with every Settings › Agents choice off.
fn all_off() -> WorkspaceSettings {
    let mut settings = WorkspaceSettings::default();
    let chat = &mut settings.agent_chat;
    chat.mentions_leave_out_ignored = false;
    chat.send_open_file = false;
    chat.send_selection = false;
    chat.context_from = ContextFrom::ThreeQuarters;
    chat.hide_history_after = HistoryAge::Never;
    chat.after_restart = orin_settings::AfterRestart::Wait;
    chat.send_key = orin_settings::SendKey::CtrlEnter;
    chat.escape = orin_settings::EscapeKey::ClosesMenus;
    chat.on_send = orin_settings::SendScroll::Stay;
    chat.pin_prompt = orin_settings::PinPrompt::Off;
    chat.conversation_view = orin_settings::ConversationView::Focus;
    chat.message_times = orin_settings::MessageTimes::Hidden;
    chat.before_send = orin_settings::BeforeSend::SendAtOnce;
    settings
}

#[test]
fn unit_the_agents_choices_round_trip() {
    let document = from_settings(&all_off(), System::Windows);
    assert_eq!(
        document["agent_chat"],
        json!({"mentions_leave_out_ignored": false, "send_open_file": false, "send_selection": false,
            "context_from": "three_quarters", "hide_history_after": "never",
            "after_restart": "wait", "send_key": "ctrl_enter", "escape": "closes_menus",
            "on_send": "stay", "pin_prompt": "off",
            "conversation_view": "focus", "message_times": "hidden",
            "before_send": "send_at_once"})
    );
    let mut other = WorkspaceSettings::default();
    let applied = apply(&document, &mut other, System::Windows);
    assert_eq!(applied.changed, ["agent_chat"]);
    assert_eq!(other.agent_chat, all_off().agent_chat);
}

#[test]
fn unit_a_document_without_them_keeps_this_computers_choices() {
    let mut settings = all_off();
    let older = json!({"schema": 1, "theme": "light"});
    let applied = apply(&older, &mut settings, System::Windows);
    assert_eq!(applied.changed, ["theme"]);
    assert_eq!(settings.agent_chat, all_off().agent_chat);
    // An Orin that knew only the first choice changes that one alone.
    let fewer = json!({"agent_chat": {"mentions_leave_out_ignored": true}});
    apply(&fewer, &mut settings, System::Windows);
    assert!(settings.agent_chat.mentions_leave_out_ignored);
    assert!(!settings.agent_chat.send_open_file && !settings.agent_chat.send_selection);
}

#[test]
fn unit_a_newer_orins_choice_survives_a_save_and_refuses_nothing() {
    let newer = json!({"schema": 1, "agent_chat": {"send_open_file": false, "future_choice": 3}});
    let mut settings = WorkspaceSettings::default();
    let applied = apply(&newer, &mut settings, System::Windows);
    assert!(applied.refused.is_empty(), "{applied:?}");
    assert!(!settings.agent_chat.send_open_file);
    let before = from_settings(&settings, System::Windows);
    settings.agent_chat.send_selection = false;
    let now = from_settings(&settings, System::Windows);
    let saved = compose(Some(&newer), &now, &before);
    assert_eq!(saved["agent_chat"]["future_choice"], 3, "kept");
    assert_eq!(saved["agent_chat"]["send_selection"], false, "this change");
    assert_eq!(saved["agent_chat"]["send_open_file"], false);
}

#[test]
fn unit_two_computers_changing_different_choices_keep_both() {
    let base = from_settings(&WorkspaceSettings::default(), System::Windows);
    let mut here = WorkspaceSettings::default();
    here.agent_chat.send_open_file = false;
    let mut there = WorkspaceSettings::default();
    there.agent_chat.send_selection = false;
    let merged = merge(
        &base,
        &from_settings(&here, System::Windows),
        &from_settings(&there, System::Windows),
    );
    assert_eq!(merged["agent_chat"]["send_open_file"], false);
    assert_eq!(merged["agent_chat"]["send_selection"], false);
    assert_eq!(merged["agent_chat"]["mentions_leave_out_ignored"], true);
}

#[test]
fn unit_a_choice_of_the_wrong_kind_is_refused_by_name() {
    let mut settings = all_off();
    let wrong = json!({"agent_chat": {"send_open_file": "yes"}});
    let applied = apply(&wrong, &mut settings, System::Windows);
    assert_eq!(applied.refused, ["agent_chat"]);
    assert_eq!(settings.agent_chat, all_off().agent_chat);
}
