/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/01 01:09:57.236372
+ Revised: 	2026/12/10 00:35:22.292823
*/

//! What a probe makes of its session's state, and the sessions held for quitting.

use super::*;
use crate::{ConfigChoice, Launch};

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

#[test]
fn unit_an_adapter_with_nothing_on_the_path_fails_its_probe_with_the_reason() {
    let empty = tempfile::tempdir().unwrap();
    let launch = Launch::on_path(Some(empty.path().as_os_str()));
    let started = ModelProbe::start(
        Provider::Claude,
        ProbeCommand::Adapter(launch),
        &ProbeSessions::default(),
    );
    let error = started.err().expect("nothing to start");
    assert!(error.to_string().contains("is not on PATH"), "{error}");
}

#[test]
fn unit_a_probe_started_while_quitting_is_refused_and_its_adapter_ends() {
    let sessions = ProbeSessions::default();
    sessions.close();
    let (session, mut child) = crate::tests::idle_session();
    let refused = sessions
        .adopt(session)
        .err()
        .expect("refused while quitting");
    assert!(
        refused.to_string().contains("Orin is quitting"),
        "{refused}"
    );
    assert_eq!(sessions.running(), 0);
    let deadline = Instant::now() + Duration::from_secs(10);
    while child.try_wait().unwrap().is_none() {
        assert!(Instant::now() < deadline, "the adapter outlived quitting");
        thread::sleep(Duration::from_millis(20));
    }
}

#[test]
fn unit_a_probe_that_cannot_start_while_quitting_reports_its_failure() {
    let sessions = ProbeSessions::default();
    sessions.close();
    let command = ProbeCommand::Program(Command::new("orin-no-such-program"));
    let outcome = probe_one(Provider::Claude, command, &sessions, Duration::from_secs(1));
    assert!(outcome.is_err());
}

#[test]
fn unit_a_look_whose_thread_panicked_or_failed_says_so() {
    let panicked: thread::Result<Result<ConfigOption>> =
        Err(Box::new("probe panicked") as Box<dyn std::any::Any + Send>);
    let error = joined(Provider::Codex, panicked).unwrap_err();
    assert_eq!(
        error.to_string(),
        "The look at Codex's models stopped unexpectedly."
    );
    let finished = joined(Provider::Codex, Ok(Ok(models()))).unwrap();
    assert_eq!(finished, models());
    let failed = joined(Provider::Codex, Ok(Err(anyhow::anyhow!("no models")))).unwrap_err();
    assert_eq!(failed.to_string(), "no models");
}
