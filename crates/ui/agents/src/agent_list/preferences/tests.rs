// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/23 17:15:09.110895
//+ Revised: 	2026/11/23 17:15:09.110895
// -----------------------------------------------------------------------------

//! The order remembered choices are sent in, and when sending ends.

use super::*;
use orin_agents::{ConfigChoice, ConfigOption, OptionOutcome, OptionResult, Provider};

fn option(id: &str, category: &str, values: &[&str]) -> ConfigOption {
    ConfigOption {
        id: id.into(),
        name: id.into(),
        category: Some(category.into()),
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

/// A ready session that lists its effort before its model, with the small model's efforts.
fn ready() -> AgentSnapshot {
    let mut snapshot = AgentSnapshot::new(Provider::Codex);
    snapshot.status = AgentStatus::Ready;
    snapshot.config_options = vec![
        option("effort", "thought_level", &["low", "medium"]),
        option("model", "model", &["small", "large"]),
    ];
    snapshot
}

fn saved(choices: &[(&str, &str)]) -> BTreeMap<String, String> {
    choices
        .iter()
        .map(|(option, value)| ((*option).into(), (*value).into()))
        .collect()
}

fn remembered(option: &str, value: &str) -> Option<Remembered> {
    Some(Remembered {
        option: option.into(),
        value: value.into(),
    })
}

/// The agent answers the change `ticket`.
fn answer(snapshot: &mut AgentSnapshot, ticket: u64, outcome: OptionOutcome) {
    snapshot.option_results.push(OptionResult {
        ticket: OptionTicket(ticket),
        outcome,
    });
}

#[test]
fn regression_an_effort_only_the_remembered_model_allows_is_sent_after_it() {
    // Choices used to be matched once, against the first model's efforts, and dropped.
    let saved = saved(&[("model", "large"), ("effort", "highest")]);
    let mut snapshot = ready();
    let mut preferences = Preferences::default();
    assert_eq!(
        preferences.next(&snapshot, &saved),
        remembered("model", "large")
    );
    preferences.sent(OptionTicket(1));
    assert_eq!(preferences.next(&snapshot, &saved), None, "not answered");
    snapshot.config_options = vec![
        option("effort", "thought_level", &["low", "highest"]),
        option("model", "model", &["large", "small"]),
    ];
    answer(&mut snapshot, 1, OptionOutcome::Taken);
    assert_eq!(
        preferences.next(&snapshot, &saved),
        remembered("effort", "highest")
    );
}

#[test]
fn unit_a_refused_choice_is_not_sent_again_and_the_next_one_is() {
    let saved = saved(&[("model", "large"), ("effort", "medium")]);
    let mut snapshot = ready();
    let mut preferences = Preferences::default();
    assert!(preferences.next(&snapshot, &saved).is_some());
    preferences.sent(OptionTicket(1));
    answer(&mut snapshot, 1, OptionOutcome::Refused);
    assert_eq!(
        preferences.next(&snapshot, &saved),
        remembered("effort", "medium")
    );
    preferences.sent(OptionTicket(2));
    answer(&mut snapshot, 2, OptionOutcome::Refused);
    assert_eq!(preferences.next(&snapshot, &saved), None);
}

#[test]
fn unit_a_session_past_its_start_keeps_what_the_agent_changes() {
    let saved = saved(&[("effort", "low")]);
    let mut snapshot = ready();
    let mut preferences = Preferences::default();
    assert_eq!(preferences.next(&snapshot, &saved), None, "already in use");
    snapshot.config_options[0].current = "medium".into();
    assert_eq!(preferences.next(&snapshot, &saved), None);

    let mut busy = ready();
    busy.status = AgentStatus::Working;
    let mut preferences = Preferences::default();
    assert_eq!(preferences.next(&busy, &saved), None);
    busy.status = AgentStatus::Ready;
    busy.config_options[0].current = "medium".into();
    assert_eq!(preferences.next(&busy, &saved), None, "a turn was run");
}

#[test]
fn unit_nothing_is_sent_before_the_session_is_ready() {
    let saved = saved(&[("model", "large")]);
    let mut snapshot = ready();
    snapshot.status = AgentStatus::AuthRequired;
    let mut preferences = Preferences::default();
    assert_eq!(preferences.next(&snapshot, &saved), None);
    snapshot.status = AgentStatus::Ready;
    assert!(preferences.next(&snapshot, &saved).is_some());
}
