/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/01 01:09:57.236372
+ Revised: 	2026/12/02 16:35:24.378852
*/

//! What a probe makes of its session's state, and the sessions held for quitting.

use super::*;
use crate::ConfigChoice;

fn snapshot(status: AgentStatus) -> AgentSnapshot {
    let mut snapshot = AgentSnapshot::new(Provider::Codex);
    snapshot.status = status;
    snapshot
}

fn models() -> ConfigOption {
    ConfigOption {
        id: "model".into(),
        name: "Model".into(),
        category: Some("model".into()),
        current: "gpt".into(),
        choices: vec![ConfigChoice {
            value: "gpt".into(),
            name: "GPT".into(),
            description: None,
        }],
        legacy_model: false,
    }
}

fn refusal(status: AgentStatus) -> String {
    listed(&snapshot(status)).unwrap_err().to_string()
}

#[test]
fn unit_a_probe_waits_while_the_engine_starts_and_takes_its_models_once_listed() {
    assert_eq!(listed(&snapshot(AgentStatus::Starting)).unwrap(), None);
    let mut ready = snapshot(AgentStatus::Ready);
    ready.config_options = vec![models()];
    assert_eq!(listed(&ready).unwrap(), Some(models()));
}

#[test]
fn unit_an_engine_that_cannot_list_its_models_says_why() {
    assert!(refusal(AgentStatus::AuthRequired).contains("isn't signed in"));
    assert!(refusal(AgentStatus::Ready).contains("no choice of model"));
    assert!(refusal(AgentStatus::Stopped).contains("was stopped"));
    let mut failed = snapshot(AgentStatus::Failed);
    failed.error = Some("npx is missing".into());
    let said = listed(&failed).unwrap_err().to_string();
    assert!(said.contains("npx is missing"), "{said}");
}

#[test]
fn unit_closed_sessions_refuse_new_probes() {
    let sessions = ProbeSessions::default();
    assert!(!sessions.is_closed());
    assert!(sessions.close().is_empty());
    assert!(sessions.is_closed());
    let started = ModelProbe::start(
        Provider::Claude,
        ProbeCommand::Program(Command::new("orin-no-such-program")),
        &sessions,
    );
    assert!(started.is_err(), "nothing starts");
    assert_eq!(sessions.running(), 0);
}
