// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 15:28:18.688274
//+ Revised: 	2026/11/18 16:01:22.377149
// -----------------------------------------------------------------------------

//! Starting an agent by name: its adapter is found on the given search path, and a search path
//! with no adapter and no `npx` is refused with the reason.

use super::support;
use orin_agents::{AgentSession, Provider};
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
