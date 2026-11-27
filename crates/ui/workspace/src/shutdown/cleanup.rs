// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/23 17:09:53.388942
//+ Revised: 	2026/11/27 03:18:00.918830
// -----------------------------------------------------------------------------

//! Everything a closing window leaves to be stopped and saved, off the UI thread and within one
//! deadline; only an install already replacing the program is waited for past it.

use super::steps::{Step, run_until, timed};
use crate::events::Event;
use crate::workspace::SettingsWriter;
use orin_agents::AgentSession;
use orin_process::background::Workers;
use orin_project::ProjectWatch;
use orin_settings::WorkspaceSettings;
use orin_terminal::Session;
use orin_ui_update::update_actions::UpdateThread;
use orin_update::install::{Relaunch, relaunch};
use std::{
    sync::{Arc, Mutex, mpsc},
    thread::JoinHandle,
    time::{Duration, Instant},
};

/// What is kept of the limit for the settings and the new version, whatever the stops take.
const SAVE_TIME: Duration = Duration::from_secs(1);
const RESTART_TIME: Duration = Duration::from_millis(400);
/// How long quitting waits for an install already replacing the program, past the limit: cut
/// off, it could leave no program to start.
const INSTALL_TIME: Duration = Duration::from_secs(30);

/// Everything the window hands over to be stopped and saved off the UI thread.
pub struct Cleanup {
    pub download: Option<UpdateThread>,
    pub workers: Option<Workers>,
    pub watch: Option<ProjectWatch>,
    pub agents: Vec<Arc<Mutex<AgentSession>>>,
    pub shell: Option<Arc<Mutex<Session>>>,
    pub receiver: mpsc::Receiver<Event>,
    pub writer: SettingsWriter,
    /// The number of the final save; newer than any save the workers asked for.
    pub generation: u64,
    pub settings: WorkspaceSettings,
    pub writable: bool,
    pub relaunch: Option<Relaunch>,
}

impl Cleanup {
    /// Stop and save everything within `limit`: the stops at once, then the settings, which the
    /// workers must no longer be writing, then the new version, which reads them. Off the UI
    /// thread, an install already replacing the program is then waited for, up to `INSTALL_TIME`
    /// more: cut off, it could leave no program to start.
    pub fn run(self, limit: Duration) {
        self.finish(Instant::now() + limit, INSTALL_TIME);
    }

    /// [`Cleanup::run`], done by `deadline`. The settings and the restart still get their time
    /// when little or none is left, which only the stops go without. A save still running past
    /// its time doesn't hold the restart back: the file is replaced whole, so the new version
    /// reads the settings before it or after it, and an update that never starts is worse than
    /// the last change lost. It runs on the UI thread, which the system ends a session over
    /// when it stops answering, so an install is waited for only until `deadline`.
    pub fn run_by(self, deadline: Instant) {
        self.finish(deadline, Duration::ZERO);
    }

    /// [`Cleanup::run_by`], then an install's end waited for until `install` past `deadline`.
    fn finish(mut self, deadline: Instant, install: Duration) {
        let deadline = deadline.max(Instant::now() + SAVE_TIME + RESTART_TIME);
        let installing = self.take_install(deadline + install);
        let save = self.save();
        let restart = self.relaunch.take().map(restart);
        let stopped = deadline - SAVE_TIME;
        run_until(stopped, self.stops(stopped));
        run_until(deadline - RESTART_TIME, save.into_iter().collect());
        run_until(deadline, restart.into_iter().collect());
        run_until(deadline + install, installing.into_iter().collect());
    }

    /// The wait for an install already replacing the program, until `until` at the latest. It
    /// runs even without a thread of its own, and is bounded then too.
    fn take_install(&mut self, until: Instant) -> Option<Step> {
        match self.download.take() {
            Some(UpdateThread::Installing(thread)) => {
                Some(Step::must_run("update install", move || {
                    wait_for_install(thread, until)
                }))
            }
            other => {
                self.download = other;
                None
            }
        }
    }

    /// What has to stop by `deadline`; none of it waits for another.
    fn stops(self, deadline: Instant) -> Vec<Step> {
        let (workers, receiver) = (self.workers, self.receiver);
        let watch = self.watch;
        let mut steps = vec![
            Step::new("background workers", move || {
                stop_workers(workers, receiver, deadline)
            }),
            Step::new("project watch", move || drop(watch)),
        ];
        let download = self.download.into_iter().filter_map(|thread| match thread {
            UpdateThread::Stopping(thread) => Some(thread),
            UpdateThread::Installing(_) => None,
        });
        steps.extend(download.map(|thread| Step::new("update download", || join_download(thread))));
        let shell = self.shell.into_iter();
        steps
            .extend(shell.map(|shell| Step::new("terminal", move || stop_shell(&shell, deadline))));
        let agents = self.agents.into_iter();
        steps.extend(agents.map(|agent| Step::new("agent", move || stop_agent(&agent))));
        steps
    }

    /// The last save of the settings, unless the file must not be written over.
    fn save(&self) -> Option<Step> {
        let (writer, generation, settings) =
            (self.writer.clone(), self.generation, self.settings.clone());
        self.writable.then(|| {
            Step::must_run("settings save", move || {
                save_settings(&writer, generation, &settings)
            })
        })
    }
}

/// Stop the workers, then whatever they finished that nobody collected: a session that had just
/// started is stopped like any other, by the same deadline.
fn stop_workers(workers: Option<Workers>, receiver: mpsc::Receiver<Event>, deadline: Instant) {
    if let Some(mut workers) = workers {
        workers.shutdown_by(deadline);
    }
    let (mut sessions, mut rest) = (Vec::new(), Vec::new());
    for event in receiver.try_iter() {
        match late_session(event, deadline) {
            Ok(step) => sessions.push(step),
            Err(event) => rest.push(event),
        }
    }
    run_until(deadline, sessions);
    rest.iter().for_each(|event| note_dropped(event));
    timed("late results", || drop((rest, receiver)));
}

/// A failure that came back too late for the window to show is logged, never dropped unseen: a
/// file's or the settings' save, a stop, the update, or a terminal or agent that didn't start.
/// Reads hold nothing of the user's.
fn note_dropped(event: &Event) {
    let failed = match event {
        Event::Shell {
            result: Err(error), ..
        } => format!("the terminal didn't start: {error:#}"),
        Event::Agent {
            result: Err(error),
            provider,
            ..
        } => format!("an agent ({provider:?}) didn't start: {error:#}"),
        Event::FileSaved {
            result: Err(error), ..
        } => format!("a file's save failed: {error}"),
        Event::Saved(Err(error)) => format!("the settings save failed: {error}"),
        Event::Stopped(Err(error)) => format!("a stop failed: {error}"),
        Event::UpdateInstalled(Err(error)) => format!("the update failed: {error}"),
        _ => return,
    };
    tracing::error!(target: "orin::exit", failed, "A failure came back after the window closed");
}

/// The step that stops the session `event` brings, or the event when it brings none.
fn late_session(event: Event, deadline: Instant) -> Result<Step, Box<Event>> {
    match event {
        Event::Shell {
            result: Ok(mut shell),
            ..
        } => Ok(Step::new("late terminal", move || {
            end_shell(&mut shell, deadline)
        })),
        // It stops as it is dropped; on a thread of its own it holds up nothing else.
        Event::Agent {
            result: Ok(agent), ..
        } => Ok(Step::new("late agent", move || drop(agent))),
        other => Err(Box::new(other)),
    }
}

/// How often the wait for an install looks whether it has ended.
const INSTALL_POLL: Duration = Duration::from_millis(20);

/// Wait for an install replacing the program to end, but not past `until`: a wait that runs on
/// the quitting thread itself would otherwise hold the quit as long as the install took.
fn wait_for_install(install: JoinHandle<()>, until: Instant) {
    while !install.is_finished() {
        if Instant::now() >= until {
            tracing::warn!(target: "orin::update", "Quitting before the update finished replacing Orin");
            return;
        }
        std::thread::sleep(INSTALL_POLL);
    }
    join_download(install);
}

/// Wait for a cancelled download to let go, or an install that has ended. The step it runs in
/// bounds the wait: a download's ends at the quit's limit.
fn join_download(download: JoinHandle<()>) {
    if download.join().is_err() {
        tracing::error!(target: "orin::update", "Update download thread panicked");
    }
}

fn stop_agent(session: &Mutex<AgentSession>) {
    let mut session = session.lock().unwrap_or_else(|poison| poison.into_inner());
    if let Err(error) = session.stop() {
        tracing::error!(%error, "Session shutdown failed");
    }
}

fn stop_shell(session: &Mutex<Session>, deadline: Instant) {
    let mut session = session.lock().unwrap_or_else(|poison| poison.into_inner());
    end_shell(&mut session, deadline);
}

fn end_shell(session: &mut Session, deadline: Instant) {
    if let Err(error) = session.stop_by(deadline) {
        tracing::error!(%error, "Shell shutdown failed");
    }
}

fn save_settings(writer: &SettingsWriter, generation: u64, settings: &WorkspaceSettings) {
    if let Err(message) = writer.write(generation, settings) {
        tracing::error!(%message, "Final workspace save failed");
    }
}

fn restart(new_version: Relaunch) -> Step {
    Step::must_run("new version", move || match relaunch(&new_version) {
        Ok(()) => tracing::info!(target: "orin::update", "New version started"),
        // The window is gone; the new version runs the next time Orin is opened.
        Err(error) => {
            tracing::error!(target: "orin::update", %error, "New version could not be started; it runs at the next start");
        }
    })
}

#[cfg(test)]
mod late_tests;
#[cfg(test)]
mod settings_order;
#[cfg(test)]
mod tests;
