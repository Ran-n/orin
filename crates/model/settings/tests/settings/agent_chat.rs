/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/30 05:41:51.828211
+ Revised: 	2026/12/02 16:35:26.194088
*/

//! Settings › Agents: on by default, absent from older files, and kept by the settings file.

use super::*;

#[test]
fn agent_chat_defaults_on_loads_from_older_files_and_round_trips() {
    assert!(
        WorkspaceSettings::default()
            .agent_chat
            .mentions_leave_out_ignored
    );
    let mut value: serde_json::Value =
        serde_json::from_str(&golden(include_str!("../golden/workspace-v3.json"))).unwrap();
    value.as_object_mut().unwrap().remove("agent_chat");
    let older = WorkspaceSettings::from_json(value).unwrap();
    assert_eq!(older.agent_chat, AgentChat::default());
    let directory = TempDir::new().unwrap();
    let store = SettingsStore::new(directory.path().join("workspace.json"));
    let mut settings = fixed_settings();
    settings.agent_chat.mentions_leave_out_ignored = false;
    store.save(&settings).unwrap();
    assert!(!store.load().unwrap().agent_chat.mentions_leave_out_ignored);
}

#[test]
fn sending_the_open_file_and_selection_defaults_on_and_is_kept() {
    let defaults = AgentChat::default();
    assert!(defaults.send_open_file && defaults.send_selection);
    // A file from before these two settings keeps its other choice and turns both on.
    let older = WorkspaceSettings::from_json(serde_json::json!({
        "agent_chat": {"mentions_leave_out_ignored": false}
    }))
    .unwrap();
    assert!(!older.agent_chat.mentions_leave_out_ignored);
    assert!(older.agent_chat.send_open_file && older.agent_chat.send_selection);
    let directory = TempDir::new().unwrap();
    let store = SettingsStore::new(directory.path().join("workspace.json"));
    let mut settings = fixed_settings();
    settings.agent_chat.send_open_file = false;
    settings.agent_chat.send_selection = false;
    store.save(&settings).unwrap();
    let loaded = store.load().unwrap().agent_chat;
    assert!(!loaded.send_open_file && !loaded.send_selection);
}

#[test]
fn the_context_meter_threshold_defaults_to_half_and_is_kept() {
    assert_eq!(AgentChat::default().context_from, ContextFrom::Half);
    // A file from before the setting shows the meter past half.
    let older = WorkspaceSettings::from_json(serde_json::json!({
        "agent_chat": {"send_open_file": false}
    }))
    .unwrap();
    assert_eq!(older.agent_chat.context_from, ContextFrom::Half);
    let directory = TempDir::new().unwrap();
    let store = SettingsStore::new(directory.path().join("workspace.json"));
    for choice in ContextFrom::ALL {
        let mut settings = fixed_settings();
        settings.agent_chat.context_from = choice;
        store.save(&settings).unwrap();
        assert_eq!(store.load().unwrap().agent_chat.context_from, choice);
    }
}

#[test]
fn the_meter_shows_above_the_threshold_and_always_from_zero() {
    let shown = |choice: ContextFrom| (0..=100).filter(|percent| choice.shows(*percent)).min();
    assert_eq!(shown(ContextFrom::Zero), Some(0));
    assert_eq!(shown(ContextFrom::Quarter), Some(26));
    assert_eq!(shown(ContextFrom::Half), Some(51));
    assert_eq!(shown(ContextFrom::ThreeQuarters), Some(76));
}

#[test]
fn the_history_age_defaults_to_fourteen_days_and_is_kept() {
    assert_eq!(
        AgentChat::default().hide_history_after,
        HistoryAge::FourteenDays
    );
    let day = std::time::Duration::from_secs(24 * 60 * 60);
    let ages: Vec<_> = HistoryAge::ALL.iter().map(|age| age.age()).collect();
    assert_eq!(
        ages,
        [
            None,
            Some(day),
            Some(2 * day),
            Some(7 * day),
            Some(14 * day)
        ]
    );
    let directory = TempDir::new().unwrap();
    let store = SettingsStore::new(directory.path().join("workspace.json"));
    for age in HistoryAge::ALL {
        let mut settings = fixed_settings();
        settings.agent_chat.hide_history_after = age;
        store.save(&settings).unwrap();
        assert_eq!(store.load().unwrap().agent_chat.hide_history_after, age);
    }
}

#[test]
fn continuing_after_a_restart_defaults_on_and_is_kept() {
    use orin_settings::AfterRestart;
    assert_eq!(AgentChat::default().after_restart, AfterRestart::Continue);
    let older = WorkspaceSettings::from_json(serde_json::json!({"agent_chat": {}})).unwrap();
    assert_eq!(older.agent_chat.after_restart, AfterRestart::Continue);
    let directory = TempDir::new().unwrap();
    let store = SettingsStore::new(directory.path().join("workspace.json"));
    let mut settings = fixed_settings();
    settings.agent_chat.after_restart = AfterRestart::Wait;
    store.save(&settings).unwrap();
    assert_eq!(
        store.load().unwrap().agent_chat.after_restart,
        AfterRestart::Wait
    );
}

#[test]
fn the_message_box_keys_default_to_enter_and_escape_stopping_and_are_kept() {
    use orin_settings::{EscapeKey, SendKey};
    let older = WorkspaceSettings::from_json(serde_json::json!({"agent_chat": {}})).unwrap();
    assert_eq!(older.agent_chat.send_key, SendKey::Enter);
    assert_eq!(older.agent_chat.escape, EscapeKey::Stops);
    let directory = TempDir::new().unwrap();
    let store = SettingsStore::new(directory.path().join("workspace.json"));
    let mut settings = fixed_settings();
    settings.agent_chat.send_key = SendKey::CtrlEnter;
    settings.agent_chat.escape = EscapeKey::ClosesMenus;
    store.save(&settings).unwrap();
    let kept = store.load().unwrap().agent_chat;
    assert_eq!(
        (kept.send_key, kept.escape),
        (SendKey::CtrlEnter, EscapeKey::ClosesMenus)
    );
}

#[test]
fn scrolling_on_send_and_pinning_default_on_and_are_kept() {
    use orin_settings::{PinPrompt, SendScroll};
    let older = WorkspaceSettings::from_json(serde_json::json!({"agent_chat": {}})).unwrap();
    assert_eq!(older.agent_chat.on_send, SendScroll::ToEnd);
    assert_eq!(older.agent_chat.pin_prompt, PinPrompt::Pin);
    let directory = TempDir::new().unwrap();
    let store = SettingsStore::new(directory.path().join("workspace.json"));
    let mut settings = fixed_settings();
    settings.agent_chat.on_send = SendScroll::Stay;
    settings.agent_chat.pin_prompt = PinPrompt::Off;
    store.save(&settings).unwrap();
    let kept = store.load().unwrap().agent_chat;
    assert_eq!(
        (kept.on_send, kept.pin_prompt),
        (SendScroll::Stay, PinPrompt::Off)
    );
}

#[test]
fn the_focus_view_is_off_by_default_toggles_and_is_kept() {
    use orin_settings::ConversationView;
    let older = WorkspaceSettings::from_json(serde_json::json!({"agent_chat": {}})).unwrap();
    assert_eq!(older.agent_chat.conversation_view, ConversationView::Full);
    assert_eq!(ConversationView::Full.toggled(), ConversationView::Focus);
    let directory = TempDir::new().unwrap();
    let store = SettingsStore::new(directory.path().join("workspace.json"));
    let mut settings = fixed_settings();
    settings.agent_chat.conversation_view = ConversationView::Focus;
    store.save(&settings).unwrap();
    assert_eq!(
        store.load().unwrap().agent_chat.conversation_view,
        ConversationView::Focus
    );
}

#[test]
fn message_times_are_shown_by_default_and_hiding_them_is_kept() {
    use orin_settings::MessageTimes;
    let older = WorkspaceSettings::from_json(serde_json::json!({"agent_chat": {}})).unwrap();
    assert_eq!(older.agent_chat.message_times, MessageTimes::Shown);
    let directory = TempDir::new().unwrap();
    let store = SettingsStore::new(directory.path().join("workspace.json"));
    let mut settings = fixed_settings();
    settings.agent_chat.message_times = MessageTimes::Hidden;
    store.save(&settings).unwrap();
    assert_eq!(
        store.load().unwrap().agent_chat.message_times,
        MessageTimes::Hidden
    );
}

#[test]
fn saving_before_sending_is_on_by_default_and_turning_it_off_is_kept() {
    use orin_settings::BeforeSend;
    let older = WorkspaceSettings::from_json(serde_json::json!({"agent_chat": {}})).unwrap();
    assert_eq!(older.agent_chat.before_send, BeforeSend::SaveFiles);
    let directory = TempDir::new().unwrap();
    let store = SettingsStore::new(directory.path().join("workspace.json"));
    let mut settings = fixed_settings();
    settings.agent_chat.before_send = BeforeSend::SendAtOnce;
    store.save(&settings).unwrap();
    assert_eq!(
        store.load().unwrap().agent_chat.before_send,
        BeforeSend::SendAtOnce
    );
}
