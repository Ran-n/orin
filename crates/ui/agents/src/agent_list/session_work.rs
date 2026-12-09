/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/18 12:53:06.427259
+ Revised: 	2026/12/02 16:35:28.503020
*/

//! Starting and stopping an agent session: the work the list hands to a background thread.

use crate::{
    events::{Event, EventSender},
    shell_data::Workplace,
};
use anyhow::Context as _;
use orin_agents::{AgentSession, Provider, chat_store};
use orin_process::{outcome, own_thread};
use std::{
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};

const STOP_FAILED: &str = "The agent could not stop cleanly. Close Orin before starting more work.";

/// Why a session with a message typed in its box isn't closed.
pub(super) const UNSENT_DRAFT: &str =
    "This session has an unsent message. Send it or clear the box before closing the session.";

const CHAT_FOLDER_LEFT: &str =
    "The chat's folder could not be deleted. Orin deletes it at its next start.";

/// What starting an agent needs: which agent, the place it works in, and how it is found.
pub(super) struct Start {
    pub provider: Provider,
    pub place: Workplace,
    /// The test fixture that stands in for the agent, when one is set up.
    pub fixture: Option<PathBuf>,
    /// The tool search path the agent's command is looked up on, with Settings › Agents ›
    /// Launch's variables and wrapper.
    pub launch: orin_agents::Launch,
    /// A new session, or a closed one opened again.
    pub again: orin_agents::Start,
    /// The name a reopened session had.
    pub title: Option<String>,
}

/// Start the agent in its place: a chat's folder is made first, and deleted again when the agent
/// doesn't start.
fn start_session(start: &Start) -> anyhow::Result<AgentSession> {
    let Some(folder) = start.place.chat() else {
        return spawn(start);
    };
    chat_store::create(folder).context("The chat's folder could not be made")?;
    let started = spawn(start);
    if started.is_err() {
        remove_chat_folder(folder);
    }
    started
}

/// The test fixture when one stands in for the agent, or its real tool, in its place's folder.
fn spawn(start: &Start) -> anyhow::Result<AgentSession> {
    let (provider, root, again) = (start.provider, start.place.root(), start.again.clone());
    let session = match &start.fixture {
        Some(executable) => {
            let command = provider.stand_in_launched(executable, &start.launch)?;
            AgentSession::reopen_command(provider, command, root, again)
        }
        None => AgentSession::reopen_in_path(provider, root, &start.launch, again),
    }?;
    session.name(start.title.clone());
    Ok(session)
}

/// What `start` gives, or why not: the list waits for an answer even when starting panics.
fn started(start: impl FnOnce() -> anyhow::Result<AgentSession>) -> anyhow::Result<AgentSession> {
    outcome("agent start", start)?
}

/// Start the agent and send the outcome to the workspace, off the UI thread.
pub(super) fn report_start(start: &Start, sender: &EventSender) {
    let result = started(|| start_session(start));
    let started = Event::Agent {
        place: start.place.clone(),
        provider: start.provider,
        result,
    };
    if sender.send(started).is_err() {
        tracing::debug!("Workspace closed during agent start");
    }
}

/// Stop a session no list shows, so nobody is waiting to be told; a chat's folder goes with it.
pub(super) fn stop_unlisted(session: &Arc<Mutex<AgentSession>>, chat: Option<&Path>) {
    if let Err(message) = end_session(std::slice::from_ref(session), chat) {
        tracing::error!(message, "Stale agent cleanup failed");
    }
}

/// Stop a session on a thread of its own, when the workers can't take it; here only when no
/// thread can be started, so a failure is still reported.
pub(super) fn stop_on_own_thread(session: Arc<Mutex<AgentSession>>, chat: Option<PathBuf>) {
    own_thread::run_on_own_thread("orin-agent-stop", move || {
        stop_unlisted(&session, chat.as_deref())
    });
}

/// Delete a chat's folder once its engine has ended; a failure is logged, and the next start
/// deletes what is left.
pub(super) fn remove_chat_folder(folder: &Path) -> bool {
    match chat_store::remove(folder) {
        Ok(()) => true,
        Err(error) => {
            tracing::warn!(target: "orin::agents", %error, path = %folder.display(), "A closed chat's folder could not be deleted");
            false
        }
    }
}

/// End a closed session: stop its engines, the one a conversation was moving to included, then
/// delete a chat's folder, which they no longer use. The first failure is what it says.
pub(super) fn end_session(
    sessions: &[Arc<Mutex<AgentSession>>],
    chat: Option<&Path>,
) -> Result<(), String> {
    let stopped: Vec<_> = sessions
        .iter()
        .map(|session| stop_session(session))
        .collect();
    let removed = match chat {
        Some(folder) if !remove_chat_folder(folder) => Err(CHAT_FOLDER_LEFT.to_owned()),
        _ => Ok(()),
    };
    stopped.into_iter().chain([removed]).collect()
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
    use super::{end_session, started};

    #[test]
    fn regression_a_start_that_panics_still_answers() {
        // Every launcher said "Another agent is starting" for the rest of the run.
        let error = started(|| panic!("failure under test")).err();
        let said = error.expect("an answer").to_string();
        assert!(said.contains("stopped unexpectedly"), "{said}");
    }

    #[test]
    fn integration_an_ended_chat_leaves_no_folder() {
        let temp = tempfile::tempdir().unwrap();
        let folder = temp.path().join("chat");
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join("draft.md"), b"left by the engine").unwrap();
        assert_eq!(end_session(&[], Some(&folder)), Ok(()));
        assert!(!folder.exists());
    }
}
