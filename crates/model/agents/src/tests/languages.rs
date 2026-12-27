/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 03:43:34.238020
+ Revised: 	2026/12/27 04:19:15.009631
*/

//! What is shown follows the language in use, also when it was found out in another one; what is
//! sent to an agent, logged or answered to the test driver stays in English.

use super::*;
use crate::{
    accounts::{Environment, SignIn, gemini_status},
    mentions::{Lines, SelectedLines},
    options,
};
use orin_i18n::{Language, within};

#[test]
fn unit_lines_are_shown_in_the_language_in_use_and_sent_in_english() {
    let selection = SelectedLines {
        name: "a.rs".into(),
        lines: Lines::new(5, 10).unwrap(),
        text: "x".into(),
    };
    let sent = selection.quoted();
    assert!(sent.starts_with("Selected lines 5–10 of a.rs:"), "{sent}");
    within(Language::Galician, || {
        assert_eq!(selection.lines.label(), "liñas 5–10");
        assert_eq!(selection.quoted(), sent);
    });
}

#[test]
fn unit_a_sign_in_found_in_one_language_is_shown_in_the_next() {
    let signed_in = gemini_status(&Environment {
        path: None,
        home: None,
        gemini_api_key: true,
    });
    within(Language::Galician, || {
        let SignIn::SignedIn(Some(detail)) = &signed_in else {
            panic!("{signed_in:?}");
        };
        assert_eq!(detail.sentence(), "Clave de API");
        let answered = serde_json::to_value(&signed_in).unwrap();
        assert_eq!(answered, json!({"state":"signed_in","detail":"API key"}));
    });
}

#[test]
fn unit_the_options_orin_knows_are_named_in_the_language_in_use() {
    let models = json!({"currentModelId":"a","availableModels":[{"modelId":"a"}]});
    let own = &options::from_session(&json!({"models":models}))[0];
    let named = |name: &str, category: &str| {
        let option = json!([{"id":"m","name":name,"category":category,"currentValue":"a",
            "options":[{"value":"a"}]}]);
        options::from_config_options(&option).remove(0)
    };
    let effort = named("Reasoning Effort", "thought_level");
    let mode = named("Approval Mode", "mode");
    let fast = named("Fast", "model_config");
    let shown = || [own, &effort, &mode, &fast].map(|option| option.shown_name().to_owned());
    assert_eq!(
        shown(),
        ["Model", "Reasoning Effort", "Approval Mode", "Fast"]
    );
    within(Language::Galician, || {
        assert_eq!(shown(), ["Modelo", "Esforzo", "Modo", "Fast"]);
        assert_eq!(own.name, "Model", "kept, and saved, in one language");
    });
}

#[test]
fn unit_a_summary_counts_files_in_galician() {
    let mut state = AgentSnapshot::new(Provider::Claude);
    state.status = AgentStatus::Ready;
    state.changed_files = vec!["a.rs".into()];
    let summary = |state: &AgentSnapshot| within(Language::Galician, || state.summary());
    assert_eq!(summary(&state), "1 ficheiro por revisar");
    state.changed_files.push("b.rs".into());
    assert_eq!(summary(&state), "2 ficheiros por revisar");
    state.status = AgentStatus::Working;
    assert_eq!(summary(&state), "Pensando… · 2 ficheiros");
}
