/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/10 00:31:43.197669
+ Revised: 	2026/12/10 00:31:43.197669
*/

//! Agent updates of the rarer kinds: unknown kinds, a mode without its id, the legacy model kept
//! beside new options, and the text of each content kind.

use super::working;
use crate::{ConfigChoice, ConfigOption, updates};
use serde_json::{Value, json};

fn choice(value: &str) -> ConfigChoice {
    ConfigChoice {
        value: value.into(),
        name: value.to_uppercase(),
        description: None,
    }
}

fn mode_option() -> ConfigOption {
    ConfigOption {
        id: "mode".into(),
        name: "Mode".into(),
        category: Some("mode".into()),
        current: "ask".into(),
        choices: vec![choice("ask"), choice("edit")],
        legacy_model: false,
    }
}

fn legacy_model() -> ConfigOption {
    ConfigOption {
        id: "model".into(),
        name: "Model".into(),
        category: Some("model".into()),
        current: "old".into(),
        choices: vec![choice("old")],
        legacy_model: true,
    }
}

fn effort_option() -> ConfigOption {
    ConfigOption {
        id: "effort".into(),
        name: "Effort".into(),
        category: None,
        current: "low".into(),
        choices: vec![choice("low")],
        legacy_model: false,
    }
}

fn update_with_kind(kind: &str) -> Value {
    json!({"sessionId":"session","update":{"sessionUpdate":kind}})
}

#[test]
fn unit_an_update_kind_outside_the_baseline_changes_nothing() {
    let mut state = working();
    let before = state.clone();
    updates::apply(&mut state, &update_with_kind("brand_new_kind")).unwrap();
    assert_eq!(state, before);
}

#[test]
fn unit_a_mode_change_marks_the_offered_mode_and_ignores_one_without_an_id() {
    let mut state = working();
    state.config_options = vec![mode_option()];
    let without_id =
        json!({"sessionId":"session","update":{"sessionUpdate":"current_mode_update"}});
    updates::apply(&mut state, &without_id).unwrap();
    assert_eq!(state.config_options[0].current, "ask", "no id, no change");
    let offered = json!({"sessionId":"session","update":{
        "sessionUpdate":"current_mode_update","currentModeId":"edit"}});
    updates::apply(&mut state, &offered).unwrap();
    assert_eq!(state.config_options[0].current, "edit");
}

#[test]
fn unit_a_new_option_list_without_a_model_keeps_the_legacy_model_first() {
    let mut state = working();
    state.config_options = vec![legacy_model()];
    updates::replace_options(&mut state, vec![effort_option()]);
    let ids: Vec<&str> = state.config_options.iter().map(|o| o.id.as_str()).collect();
    assert_eq!(ids, ["model", "effort"]);
}

#[test]
fn unit_a_new_option_list_with_its_own_model_drops_the_legacy_one() {
    let mut state = working();
    state.config_options = vec![legacy_model()];
    let mut model = mode_option();
    model.id = "model".into();
    model.category = Some("model".into());
    updates::replace_options(&mut state, vec![model]);
    assert_eq!(state.config_options.len(), 1);
    assert!(!state.config_options[0].legacy_model);
}

#[test]
fn unit_each_content_kind_has_the_text_it_is_shown_as() {
    let text = |content: Value| updates::content_text(&content);
    assert_eq!(text(json!({"type":"text","text":"hi"})), "hi");
    assert_eq!(
        text(json!({"type":"resource","resource":{"text":"body"}})),
        "body"
    );
    assert_eq!(
        text(json!({"type":"resource","resource":{"uri":"file:///a.rs"}})),
        "[Resource: file:///a.rs]"
    );
    assert_eq!(
        text(json!({"type":"resource","resource":{}})),
        "[Resource: unknown]"
    );
    assert_eq!(
        text(json!({"type":"resource_link","uri":"file:///b.rs"})),
        "[Resource] file:///b.rs"
    );
    assert_eq!(text(json!({"type":"image"})), "[Unsupported image content]");
    assert_eq!(text(json!({"text":"untyped"})), "[Malformed agent content]");
}
