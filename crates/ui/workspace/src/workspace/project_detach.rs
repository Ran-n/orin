/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/16 12:25:44.635478
+ Revised: 	2026/12/23 17:26:00.282834
*/

//! Taking the project out of the window, and stopping what belonged to it.

use crate::{
    code_view::CodeView,
    events::{Event, EventSender},
    project_model::ProjectModel,
    shared::SharedAccess,
    workspace::Workspace,
};
use gpui::{App, Context, Point};
use orin_agents::AgentSession;
use orin_process::outcome;
use orin_project::ProjectWatch;
use orin_settings::Page;
use orin_terminal::Session;
use std::{
    io,
    path::Path,
    sync::{Arc, Mutex},
};

const AGENT_STOP_FAILED: &str = "An agent could not stop cleanly.";
const SHELL_STOP_FAILED: &str = "The terminal could not stop cleanly.";
const HISTORY_SAVE_FAILED: &str =
    "The list of past sessions could not be saved, so its open sessions won't come back next time.";

/// The thread that cleans up a left folder when no worker can.
const CLEANUP_THREAD: &str = "orin-project-stop";

/// Stops what belonged to the folder being left; run on a worker.
pub(crate) type Cleanup = Box<dyn FnOnce() -> io::Result<()> + Send>;

/// Run `cleanup`; a panic in it is an error like any other, since the window waits for an answer.
pub(crate) fn run_cleanup(cleanup: Cleanup) -> io::Result<()> {
    outcome("project cleanup", cleanup)
        .map_err(io::Error::other)
        .flatten()
}

pub(crate) const CLEANUP_FAILED: &str =
    "The previous sessions could not stop cleanly. Close Orin before starting more work.";

/// Stops what belonged to a project just closed; a session that would not stop is shown.
pub(super) fn report_cleanup(cleanup: Cleanup, sender: &EventSender) {
    let Err(error) = run_cleanup(cleanup) else {
        return;
    };
    tracing::error!(%error, "Project cleanup failed");
    let failed = Event::Stopped(Err(CLEANUP_FAILED.into()));
    if sender.send(failed).is_err() {
        tracing::debug!(target: "orin::project", "Workspace closed during project cleanup");
    }
}

/// What a closed project leaves running, to be stopped off the UI thread.
struct Detached {
    /// The project's session history, with the sessions open as it closed.
    history: Option<orin_agents::history::History>,
    agents: Vec<Arc<Mutex<AgentSession>>>,
    shell: Option<Arc<Mutex<Session>>>,
    watch: Option<ProjectWatch>,
}

impl Detached {
    fn stop(self) -> io::Result<()> {
        drop(self.watch);
        let mut errors = stop_agents(self.agents);
        if let Some(history) = self.history
            && let Err(error) = history.save()
        {
            let reason = format!("{error:#}");
            tracing::error!(error = %reason, "session history could not be saved while closing its project");
            errors.push(HISTORY_SAVE_FAILED);
        }
        errors.extend(self.shell.and_then(stop_shell));
        if errors.is_empty() {
            return Ok(());
        }
        Err(io::Error::other(errors.join(" ")))
    }
}

/// Stops each agent, returning a message for every one that would not stop.
fn stop_agents(agents: Vec<Arc<Mutex<AgentSession>>>) -> Vec<&'static str> {
    let mut errors = Vec::new();
    for session in agents {
        let mut session = session.lock().unwrap_or_else(|poison| poison.into_inner());
        if let Err(error) = session.stop() {
            tracing::error!(%error, "Agent could not stop while closing its project");
            errors.push(AGENT_STOP_FAILED);
        }
    }
    errors
}

/// Stops the shell, returning its message when it would not stop.
fn stop_shell(shell: Arc<Mutex<Session>>) -> Option<&'static str> {
    let mut session = shell.lock().unwrap_or_else(|poison| poison.into_inner());
    match session.stop() {
        Ok(()) => None,
        Err(error) => {
            tracing::error!(%error, "Shell could not stop while closing its project");
            Some(SHELL_STOP_FAILED)
        }
    }
}

impl Workspace {
    /// Run `work`, which owns a left folder's sessions, on a worker, which a quit waits for. A
    /// full queue would drop it, and stop them, on the UI thread: it gets a thread of its own, and
    /// runs here only when none can be started, since the window waits to hear the folder closed.
    /// A quit doesn't wait for that thread: what it hasn't stopped by then ends with Orin, as a
    /// worker's job cut off at the quit deadline does.
    pub(crate) fn submit_cleanup(&self, work: impl FnOnce() + Send + 'static, cx: &App) {
        self.run_off_the_ui_thread(CLEANUP_THREAD, work, cx);
    }

    /// Take the project out of the window, and return what stops its sessions.
    pub(crate) fn detach_project(&mut self, cx: &mut Context<Self>) -> Cleanup {
        let watch = self.project_model.update(cx, ProjectModel::forget);
        let history = self
            .agent_list
            .update(cx, |list, cx| list.history_at_close(cx));
        let detached = Detached {
            history,
            agents: self.agent_list.update(cx, |list, cx| {
                // What follows the list (the changes, the tiles, the tabs) sees its agents go.
                cx.notify();
                list.detach()
            }),
            shell: self.terminal.update(cx, |terminal, _| terminal.detach()),
            watch,
        };
        self.forget_project(cx);
        self.changed(cx);
        Box::new(move || detached.stop())
    }

    /// Take out what the project at `path`, set aside, left running, and return what stops it.
    pub(super) fn detach_aside(&mut self, path: &Path, cx: &mut Context<Self>) -> Cleanup {
        let (agents, history) = self
            .agent_list
            .update(cx, |list, cx| list.detach_aside(path, cx));
        let detached = Detached {
            history,
            agents,
            shell: self
                .terminal
                .update(cx, |terminal, _| terminal.detach_aside(path)),
            // It was not watched while it wasn't shown.
            watch: None,
        };
        Box::new(move || detached.stop())
    }

    /// Back to the state of a window with no folder open, on the Welcome page.
    fn forget_project(&mut self, cx: &mut Context<Self>) {
        for code in self.code_views().map(gpui::Entity::clone) {
            code.update(cx, CodeView::forget);
        }
        self.sync_project_folder(cx);
        self.settle_settings_page(cx);
        self.page_scrolls.welcome.set_offset(Point::default());
        let mut shared = self.shared.as_mut(cx);
        let settings = &mut shared.settings;
        settings.project = None;
        settings.forget_folder();
        settings.active_session = 0;
        settings.page = Some(Page::Welcome);
    }
}
