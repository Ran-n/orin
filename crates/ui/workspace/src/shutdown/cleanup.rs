/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/23 17:09:53.388942
+ Revised: 	2026/12/24 00:49:11.187448
*/

//! Everything a closing window leaves to be stopped and saved, off the UI thread and within one
//! deadline; only an install already replacing the program is waited for past it.

mod stops;

use super::steps::{Step, run_until};
use crate::events::Event;
use crate::workspace::SettingsWriter;
use orin_agents::AgentSession;
use orin_process::background::Workers;
use orin_project::ProjectWatch;
use orin_settings::WorkspaceSettings;
use orin_terminal::Session;
use orin_ui_account::AccountThread;
use orin_ui_update::update_actions::UpdateThread;
use orin_update::install::Relaunch;
use std::{
    path::PathBuf,
    sync::{Arc, Mutex, mpsc},
    time::{Duration, Instant},
};
#[cfg(test)]
use stops::note_dropped;
use stops::{
    join_download, remove_chats, remove_images, restart, save_settings, stop_agent, stop_shell,
    stop_workers, wait_for_install,
};

/// Write every project's session history; a failure is logged, since nothing is left to show it,
/// and doesn't keep the others from being written.
fn save_histories(histories: &[orin_agents::history::History]) {
    for history in histories {
        if let Err(error) = history.save() {
            let reason = format!("{error:#}");
            tracing::error!(target: "orin::exit", error = %reason, "session history could not be saved at quit");
        }
    }
}

/// What is kept of the limit for the settings and the new version, whatever the stops take.
const SAVE_TIME: Duration = Duration::from_secs(1);
const RESTART_TIME: Duration = Duration::from_millis(400);
/// How long quitting waits for an install already replacing the program, past the limit: cut
/// off, it could leave no program to start.
const INSTALL_TIME: Duration = Duration::from_secs(30);

/// When the last save has to be done: at `deadline`, or in time for the new version to start by then.
fn saved_by(deadline: Instant, restart: Option<&Step>) -> Instant {
    match restart {
        Some(_) => deadline - RESTART_TIME,
        None => deadline,
    }
}

/// Everything the window hands over to be stopped and saved off the UI thread.
pub struct Cleanup {
    pub download: Option<UpdateThread>,
    /// The Orin account's requests; a running one is cancelled, and only the last preferences
    /// change, sent with it, is waited for, within the limit.
    pub account: Option<AccountThread>,
    pub last_sync: Option<orin_account::SyncJob>,
    pub workers: Option<Workers>,
    pub watch: Option<ProjectWatch>,
    pub agents: Vec<Arc<Mutex<AgentSession>>>,
    /// Every open project's terminal.
    pub shells: Vec<Arc<Mutex<Session>>>,
    pub receiver: mpsc::Receiver<Event>,
    pub writer: SettingsWriter,
    /// The number of the final save; newer than any save the workers asked for.
    pub generation: u64,
    pub settings: WorkspaceSettings,
    pub writable: bool,
    pub relaunch: Option<Relaunch>,
    /// This Orin's folder of sent images, deleted once the agents have stopped.
    pub images: PathBuf,
    /// This Orin's folder of chats, each chat's scratch folder in it, deleted once the agents
    /// have stopped; `None` without a data folder, when no chat could start.
    pub chats: Option<PathBuf>,
    /// Each open project's session history, with its sessions open now, to bring them back next time.
    pub histories: Vec<orin_agents::history::History>,
}

impl Cleanup {
    /// Stop and save everything within `limit`: the stops at once, then the settings, which the
    /// workers must no longer be writing, and the sent images and chat folders, which the agents no
    /// longer write,
    /// then the new version, which reads the settings. Off the UI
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
        let images = self.images.clone();
        let images = Step::must_run("sent images", move || remove_images(&images));
        let chats = self.chats.take();
        let chats = chats.map(|chats| Step::must_run("chat folders", move || remove_chats(&chats)));
        let histories = std::mem::take(&mut self.histories);
        let history = (!histories.is_empty())
            .then(|| Step::must_run("session history", move || save_histories(&histories)));
        let restart = self.relaunch.take().map(restart);
        let saved = saved_by(deadline, restart.as_ref());
        let stopped = deadline - SAVE_TIME;
        run_until(stopped, self.stops(stopped));
        run_until(
            saved,
            save.into_iter()
                .chain([images])
                .chain(chats)
                .chain(history)
                .collect(),
        );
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
        let (watch, last_sync) = (self.watch, self.last_sync);
        let mut steps = vec![
            Step::new("background workers", move || {
                stop_workers(workers, receiver, deadline)
            }),
            Step::new("project watch", move || drop(watch)),
        ];
        if let Some(thread) = self.account {
            steps.push(Step::new("orin account", move || thread.stop(last_sync)));
        }
        let download = self.download.into_iter().filter_map(|thread| match thread {
            UpdateThread::Stopping(thread) => Some(thread),
            UpdateThread::Installing(_) => None,
        });
        steps.extend(download.map(|thread| Step::new("update download", || join_download(thread))));
        let shell = self.shells.into_iter();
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

#[cfg(test)]
mod late_tests;
#[cfg(test)]
mod settings_order;
#[cfg(test)]
mod tests;
