// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 12:53:06.427259
//+ Revised: 	2026/11/26 16:03:00.542387
// -----------------------------------------------------------------------------

//! Starting and stopping an agent session: the work the list hands to a background thread.

use crate::{
    events::{Event, EventSender},
    shell_data::ShellFolder,
};
use orin_agents::{AgentSession, Provider};
use orin_process::{outcome, own_thread};
use std::{
    ffi::OsString,
    path::PathBuf,
    sync::{Arc, Mutex},
};

const STOP_FAILED: &str = "The agent could not stop cleanly. Close Orin before starting more work.";

/// Why a session with a message typed in its box isn't closed.
pub(super) const UNSENT_DRAFT: &str =
    "This session has an unsent message. Send it or clear the box before closing the session.";

/// What starting an agent needs: which agent, the folder it works in, and how it is found.
pub(super) struct Start {
    pub provider: Provider,
    pub folder: ShellFolder,
    /// The test fixture that stands in for the agent, when one is set up.
    pub fixture: Option<PathBuf>,
    /// The tool search path the agent's command is looked up on.
    pub tool_path: Option<OsString>,
}

/// Start the agent in its folder: the test fixture when one stands in for it, or its real tool.
fn start_session(start: &Start) -> anyhow::Result<AgentSession> {
    let (provider, root) = (start.provider, start.folder.root.as_path());
    match &start.fixture {
        Some(executable) => {
            AgentSession::spawn_command(provider, std::process::Command::new(executable), root)
        }
        None => AgentSession::spawn_in_path(provider, root, start.tool_path.as_deref()),
    }
}

/// What `start` gives, or why not: the list waits for an answer even when starting panics.
fn started(start: impl FnOnce() -> anyhow::Result<AgentSession>) -> anyhow::Result<AgentSession> {
    outcome("agent start", start)?
}

/// Start the agent and send the outcome to the workspace, off the UI thread.
pub(super) fn report_start(start: &Start, sender: &EventSender) {
    let result = started(|| start_session(start));
    let started = Event::Agent {
        generation: start.folder.generation,
        provider: start.provider,
        result,
    };
    if sender.send(started).is_err() {
        tracing::debug!("Workspace closed during agent start");
    }
}

/// Stop a session no list shows, so nobody is waiting to be told.
pub(super) fn stop_unlisted(session: &Mutex<AgentSession>) {
    if let Err(message) = stop_session(session) {
        tracing::error!(message, "Stale agent cleanup failed");
    }
}

/// Stop a session on a thread of its own, when the workers can't take it; here only when no
/// thread can be started, so a failure is still reported.
pub(super) fn stop_on_own_thread(session: Arc<Mutex<AgentSession>>) {
    own_thread::run_on_own_thread("orin-agent-stop", move || stop_unlisted(&session));
}

pub(super) fn stop_session(session: &Mutex<AgentSession>) -> Result<(), String> {
    let mut session = session.lock().unwrap_or_else(|poison| poison.into_inner());
    session.stop().map_err(|error| {
        tracing::error!(%error, "Agent stop failed");
        STOP_FAILED.into()
    })
}

#[cfg(test)]
mod tests {
    use super::started;

    #[test]
    fn regression_a_start_that_panics_still_answers() {
        // Every launcher said "Another agent is starting" for the rest of the run.
        let error = started(|| panic!("failure under test")).err();
        let said = error.expect("an answer").to_string();
        assert!(said.contains("stopped unexpectedly"), "{said}");
    }
}
