/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/01 01:09:57.258694
+ Revised: 	2026/12/02 18:01:30.930443
*/

//! Looking at an engine's models with the offline fixture: the list arrives, and the adapter and
//! its folder are gone afterwards, also when it hangs or Orin quits.

use super::support::ended;
use orin_agents::{ModelProbe, ProbeCommand, ProbeSessions, Provider, model_probe};
use std::{
    thread,
    time::{Duration, Instant},
};

/// Longer than the fixture takes to start on a loaded machine.
const LIMIT: Duration = Duration::from_secs(20);

fn fixture(provider: Provider, mode: &str) -> ProbeCommand {
    let mut command = provider.stand_in(env!("CARGO_BIN_EXE_orin-acp-fixture").as_ref());
    command.env("ORIN_ACP_FIXTURE_MODE", mode);
    ProbeCommand::Program(command)
}

#[test]
fn integration_a_probe_reads_the_models_then_leaves_no_process_or_folder() {
    let sessions = ProbeSessions::default();
    let probe = ModelProbe::start(
        Provider::Codex,
        fixture(Provider::Codex, "permission"),
        &sessions,
    )
    .unwrap();
    let (process, folder) = (probe.process_id(), probe.folder().to_owned());
    assert!(folder.is_dir());
    assert_eq!(sessions.running(), 1);
    let models = probe.finish(LIMIT).unwrap();
    let values: Vec<_> = models
        .choices
        .iter()
        .map(|choice| choice.value.as_str())
        .collect();
    assert_eq!(
        values,
        ["gpt-fixture", "gpt-fixture-mini"],
        "the engine it stood in for"
    );
    assert!(ended(process), "the adapter ended");
    assert!(!folder.exists(), "the folder was deleted");
    assert_eq!(sessions.running(), 0);
}

#[test]
fn integration_a_probe_that_hangs_ends_at_its_limit_with_the_reason() {
    let sessions = ProbeSessions::default();
    let probe = ModelProbe::start(
        Provider::Gemini,
        fixture(Provider::Gemini, "silent-session"),
        &sessions,
    )
    .unwrap();
    let (process, folder) = (probe.process_id(), probe.folder().to_owned());
    let started = Instant::now();
    let refused = probe
        .finish(Duration::from_millis(500))
        .unwrap_err()
        .to_string();
    assert!(
        started.elapsed() < Duration::from_secs(10),
        "ended at the limit"
    );
    assert!(
        refused.contains("didn't list its models within"),
        "{refused}"
    );
    assert!(ended(process));
    assert!(!folder.exists());
}

#[test]
fn integration_probes_run_side_by_side_and_each_answers() {
    let sessions = ProbeSessions::default();
    let engines = vec![
        (Provider::Claude, fixture(Provider::Claude, "permission")),
        (Provider::Gemini, fixture(Provider::Gemini, "auth")),
    ];
    let answers = model_probe::probe_all(engines, &sessions, LIMIT);
    assert_eq!(answers[0].0, Provider::Claude);
    assert_eq!(answers[0].1.as_ref().unwrap().current, "fixture-fast");
    let refused = answers[1].1.as_ref().unwrap_err().to_string();
    assert!(refused.contains("isn't signed in"), "{refused}");
}

#[test]
fn integration_quitting_ends_a_running_probe_at_once() {
    let sessions = ProbeSessions::default();
    let probe = ModelProbe::start(
        Provider::Claude,
        fixture(Provider::Claude, "silent-session"),
        &sessions,
    )
    .unwrap();
    let process = probe.process_id();
    let waiting = thread::spawn(move || probe.finish(LIMIT));
    for session in sessions.close() {
        session.lock().unwrap().stop().unwrap();
    }
    assert!(ended(process), "quitting ended the adapter");
    let refused = waiting.join().unwrap().unwrap_err().to_string();
    assert!(refused.contains("was stopped"), "{refused}");
}
