/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/10 00:31:18.168746
+ Revised: 	2026/12/10 00:31:18.168746
*/

//! The synced document as this computer composes it over the last synced one: the shortcuts of the
//! other systems and the choices this Orin doesn't know survive, a change this computer made wins,
//! and a document missing a part takes this computer's.

use orin_account::preferences::{SCHEMA, System, compose, schema_of};
use serde_json::{Value, json};

#[test]
fn unit_each_system_has_its_name_for_its_shortcuts() {
    assert_eq!(System::Windows.key(), "windows");
    assert_eq!(System::Linux.key(), "linux");
    assert_eq!(System::Macos.key(), "macos");
}

#[test]
fn unit_a_document_without_a_schema_is_schema_one() {
    assert_eq!(schema_of(&json!({})), 1);
    assert_eq!(schema_of(&json!({"schema": 2})), 2);
}

#[test]
fn unit_compose_keeps_the_other_systems_shortcuts_and_takes_this_ones_change() {
    let base = json!({"schema": 1, "keymaps": {
        "linux": {"a": ["ctrl-a"]},
        "windows": {"b": ["ctrl-b"]},
    }});
    let now = json!({"keymaps": {"windows": {"c": ["ctrl-c"]}}});
    let before = json!({"keymaps": {"windows": {"b": ["ctrl-b"]}}});
    let document = compose(Some(&base), &now, &before);
    assert_eq!(document["keymaps"]["linux"], json!({"a": ["ctrl-a"]}));
    assert_eq!(document["keymaps"]["windows"], json!({"c": ["ctrl-c"]}));
    assert_eq!(document["schema"], json!(SCHEMA));
}

#[test]
fn unit_compose_takes_this_computers_shortcuts_where_the_base_has_none() {
    let base = json!({"keymaps": {"linux": {}}});
    let now = json!({"keymaps": {"windows": {"c": ["ctrl-c"]}}});
    let document = compose(Some(&base), &now, &json!({}));
    assert_eq!(document["keymaps"]["windows"], json!({"c": ["ctrl-c"]}));
    assert_eq!(document["keymaps"]["linux"], json!({}));
}

#[test]
fn unit_compose_keeps_the_choices_it_does_not_know_and_takes_the_ones_changed() {
    let base = json!({"agent_chat": {"send_key": "enter", "future_choice": 7}});
    let now = json!({"agent_chat": {"send_key": "shift_enter", "escape": "stops"}});
    let before = json!({"agent_chat": {"send_key": "enter", "escape": "stops"}});
    let document = compose(Some(&base), &now, &before);
    assert_eq!(document["agent_chat"]["send_key"], json!("shift_enter"));
    assert_eq!(document["agent_chat"]["future_choice"], json!(7));
    assert_eq!(document["agent_chat"]["escape"], json!("stops"));
}

#[test]
fn unit_compose_without_a_base_or_choices_starts_empty_and_keeps_the_schema() {
    let now: Value = json!({"theme": "light"});
    let document = compose(None, &now, &json!({}));
    assert_eq!(document["theme"], json!("light"));
    assert_eq!(document["agent_chat"], json!({}));
    assert_eq!(document["keymaps"], json!({}));
    assert_eq!(document["schema"], json!(SCHEMA));
}
