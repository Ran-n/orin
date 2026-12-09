/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/18 15:28:18.688274
+ Revised: 	2026/12/02 16:35:25.472811
*/

//! Starting an agent by name: its adapter is found on the given search path, and a search path
//! with no adapter and no `npx` is refused with the reason.

use super::support;
use orin_agents::{AgentSession, Launch, NO_SUCH_PROGRAM, Provider, Start};
use std::{fs, path::Path};
use tempfile::TempDir;

/// Copy the offline fixture into `folder` under the name Claude's ACP adapter is launched by.
fn adapter_on_path(folder: &Path) {
    let adapter = folder.join(format!("claude-agent-acp{}", std::env::consts::EXE_SUFFIX));
    fs::copy(env!("CARGO_BIN_EXE_orin-acp-fixture"), adapter).unwrap();
}

#[test]
fn integration_an_adapter_found_on_the_given_path_is_started_and_reaches_ready() {
    let search_path = TempDir::new().unwrap();
    adapter_on_path(search_path.path());
    let cwd = TempDir::new().unwrap();
    let mut session = AgentSession::spawn_in_path(
        Provider::Claude,
        cwd.path(),
        Some(search_path.path().as_os_str()),
    )
    .unwrap();
    support::ready(&session);
    session.stop().unwrap();
}

#[test]
fn integration_a_search_path_with_no_adapter_or_npx_is_refused_with_the_reason() {
    let empty = TempDir::new().unwrap();
    let cwd = TempDir::new().unwrap();
    let refusal =
        AgentSession::spawn_in_path(Provider::Gemini, cwd.path(), Some(empty.path().as_os_str()))
            .err()
            .expect("no adapter and no npx on the path");
    let message = refusal.to_string();
    assert!(message.contains("is not on PATH"), "{message}");
    assert!(message.contains("Node.js"), "{message}");
}

#[test]
fn integration_the_launch_variables_reach_the_adapter() {
    let search_path = TempDir::new().unwrap();
    adapter_on_path(search_path.path());
    let cwd = TempDir::new().unwrap();
    let log = cwd.path().join("wire.jsonl");
    let launch = Launch {
        tool_path: Some(search_path.path().as_os_str().to_owned()),
        env: vec![
            ("ORIN_TEST_VALUE".into(), "42".into()),
            (
                "ORIN_ACP_FIXTURE_LOG".into(),
                log.to_string_lossy().into_owned(),
            ),
        ],
        wrapper: None,
    };
    let mut session =
        AgentSession::reopen_in_path(Provider::Claude, cwd.path(), &launch, Start::New).unwrap();
    support::ready(&session);
    session.stop().unwrap();
    let written = fs::read_to_string(&log).unwrap();
    assert!(written.contains(r#""orin_test_value":"42""#), "{written}");
}

#[test]
fn integration_a_missing_wrapper_fails_the_start_with_its_message() {
    let search_path = TempDir::new().unwrap();
    adapter_on_path(search_path.path());
    let cwd = TempDir::new().unwrap();
    let launch = Launch {
        tool_path: Some(search_path.path().as_os_str().to_owned()),
        env: Vec::new(),
        wrapper: Some("no-such-wrapper-orin".into()),
    };
    let refusal = AgentSession::reopen_in_path(Provider::Claude, cwd.path(), &launch, Start::New)
        .err()
        .expect("the wrapper isn't anywhere");
    assert!(refusal.to_string().contains(NO_SUCH_PROGRAM), "{refusal}");
}
