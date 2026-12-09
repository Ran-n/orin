/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/16 12:25:37.934249
+ Revised: 	2026/12/02 16:35:24.441913
*/

//! Reading the options an agent offers, and the request that changes one.

use super::*;

#[test]
fn regression_endless_options_and_choices_are_cut_and_overlong_values_left_out() {
    // A picker of unlimited choices used to be drawn whole, in one menu.
    let choices: Vec<_> = (0..=MAX_CHOICES)
        .map(|index| json!({"value": index.to_string(), "name": "n".repeat(5_000)}))
        .collect();
    let option =
        |id: String| json!({"id": id, "type": "select", "currentValue": "0", "options": choices});
    let offered: Vec<_> = (0..=MAX_OPTIONS).map(|id| option(id.to_string())).collect();
    let options = from_config_options(&json!(offered));
    assert_eq!(options.len(), MAX_OPTIONS);
    assert_eq!(options[0].choices.len(), MAX_CHOICES);
    assert!(options[0].choices[0].name.len() < 5_000);
    let overlong = json!([{"id": "m", "currentValue": "a", "options": [
        {"value": "a"}, {"value": "x".repeat(5_000)}]}]);
    assert_eq!(from_config_options(&overlong)[0].choices.len(), 1);
}

#[test]
fn regression_an_option_with_an_overlong_current_value_is_left_out() {
    // It was kept whole and drawn as the picker's label, up to a message's 16 MiB.
    let long = "x".repeat(5_000);
    let current = json!([{"id": "m", "currentValue": long, "options": [{"value": "a"}]}]);
    assert!(from_config_options(&current).is_empty());
    let models = json!({"models": {"currentModelId": long, "availableModels": [{"modelId": "a"}]}});
    assert!(from_session(&models).is_empty());
}

fn claude_like() -> Value {
    json!({
        "sessionId": "s",
        "configOptions": [
            {"id": "mode", "name": "Mode", "category": "mode", "type": "select", "currentValue": "default",
             "options": [{"value": "default", "name": "Default"}, {"value": "plan", "name": "Plan"}]},
            {"id": "model", "name": "Model", "category": "model", "type": "select", "currentValue": "opus",
             "options": [{"group": "latest", "name": "Latest",
                          "options": [{"value": "opus", "name": "Opus"}, {"value": "sonnet", "name": "Sonnet"}]}]},
            {"id": "fast", "name": "Fast", "category": "model_config", "type": "select", "currentValue": "off",
             "options": [{"value": "on", "name": "On"}, {"value": "off", "name": "Off"}]},
            {"id": "notes", "name": "Notes", "type": "text", "currentValue": ""},
            {"id": "", "type": "select", "currentValue": "x", "options": [{"value": "x"}]}
        ]
    })
}

#[test]
fn unit_config_options_are_read_with_grouped_choices() {
    let options = from_session(&claude_like());
    let ids: Vec<&str> = options.iter().map(|option| option.id.as_str()).collect();
    assert_eq!(ids, ["mode", "model", "fast"]);
    let model = &options[1];
    assert_eq!(model.current_name(), "Opus");
    assert!(model.offers("sonnet") && !model.offers("gpt"));
    assert!(model.shown() && options[0].shown() && !options[2].shown());
    assert!(!model.legacy_model);
}

#[test]
fn unit_older_model_lists_become_a_model_option() {
    let result = json!({
        "sessionId": "s",
        "models": {"currentModelId": "gpt-a", "availableModels": [
            {"modelId": "gpt-a", "name": "GPT A"}, {"modelId": "gpt-b"}]},
        "configOptions": [{"id": "effort", "category": "thought_level", "type": "select",
                           "currentValue": "low", "options": [{"value": "low"}, {"value": "high"}]}]
    });
    let options = from_session(&result);
    assert_eq!(options[0].id, "model");
    assert!(options[0].legacy_model);
    assert_eq!(options[0].choices[1].name, "gpt-b");
    assert_eq!(options[1].current_name(), "low");
}

#[test]
fn unit_models_are_ignored_when_config_options_already_list_one() {
    let mut result = claude_like();
    result["models"] = json!({"currentModelId": "x", "availableModels": [{"modelId": "x"}]});
    let options = from_session(&result);
    assert_eq!(
        options
            .iter()
            .filter(|option| option.category.as_deref() == Some("model"))
            .count(),
        1
    );
    assert!(from_session(&json!({"sessionId": "s"})).is_empty());
}

#[test]
fn unit_set_requests_use_the_method_the_agent_understands() {
    let options = from_session(&claude_like());
    let request = set_request(7, "s", &options[1], "sonnet");
    assert_eq!(request["method"], "session/set_config_option");
    assert_eq!(
        request["params"],
        json!({"sessionId": "s", "configId": "model", "value": "sonnet"})
    );
    let legacy = from_session(
        &json!({"models": {"currentModelId": "a", "availableModels": [{"modelId": "a"}]}}),
    );
    let request = set_request(8, "s", &legacy[0], "a");
    assert_eq!(request["method"], "session/set_model");
    assert_eq!(request["params"], json!({"sessionId": "s", "modelId": "a"}));
}

/// A mode option offering `values`, the first of them current.
fn modes(values: &[&str]) -> ConfigOption {
    ConfigOption {
        id: "mode".into(),
        name: "Mode".into(),
        category: Some(MODE.into()),
        current: values[0].into(),
        choices: values
            .iter()
            .map(|value| ConfigChoice {
                value: (*value).into(),
                name: (*value).into(),
                description: None,
            })
            .collect(),
        legacy_model: false,
    }
}

#[test]
fn unit_each_engines_asking_mode_is_found_among_its_modes() {
    let claude = modes(&["acceptEdits", "default", "plan", "bypassPermissions"]);
    assert!(claude.is_mode() && !claude.is_model());
    assert_eq!(claude.asking_value(), Some("default"));
    assert_eq!(
        modes(&["auto", "read-only", "full-access"]).asking_value(),
        Some("read-only")
    );
    assert_eq!(modes(&["code", "ask", "plan"]).asking_value(), Some("ask"));
    assert_eq!(
        modes(&["yolo"]).asking_value(),
        None,
        "a mode Orin doesn't know asks nothing of it"
    );
}
