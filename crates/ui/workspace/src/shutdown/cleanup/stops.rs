/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/30 04:53:37.423235
+ Revised: 	2026/12/27 05:07:08.170692
*/

//! How each part a closing window hands over is stopped or saved: the workers and what they
//! finished too late, an install or download, the agents, the terminal, the settings, the sent
//! images and chat folders, and the new version's start.

use crate::events::Event;
use crate::shutdown::steps::{Step, run_until, timed};
use crate::workspace::SettingsWriter;
use orin_agents::AgentSession;
use orin_i18n::{Language, within};
use orin_process::background::Workers;
use orin_settings::WorkspaceSettings;
use orin_terminal::Session;
use orin_update::install::{Relaunch, relaunch};
use std::{
    path::Path,
    sync::{Mutex, mpsc},
    thread::JoinHandle,
    time::{Duration, Instant},
};

/// Stop the workers, then whatever they finished that nobody collected: a session that had just
/// started is stopped like any other, by the same deadline.
pub(super) fn stop_workers(
    workers: Option<Workers>,
    receiver: mpsc::Receiver<Event>,
    deadline: Instant,
) {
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
pub(super) fn note_dropped(event: &Event) {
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
        // Their words are for the screen, in its language; whoever failed logged why.
        Event::Saved(Err(_)) => "the settings save failed".to_owned(),
        Event::Stopped(Err(_)) => "a stop failed".to_owned(),
        Event::UpdateInstalled(Err(error)) => format!("the update failed: {error}"),
        _ => return,
    };
    tracing::error!(target: "orin::exit", failed, "A failure came back after the window closed");
}

/// The step that stops the session `event` brings, or the event when it brings none.
pub(super) fn late_session(event: Event, deadline: Instant) -> Result<Step, Box<Event>> {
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
pub(super) fn wait_for_install(install: JoinHandle<()>, until: Instant) {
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
pub(super) fn join_download(download: JoinHandle<()>) {
    if download.join().is_err() {
        tracing::error!(target: "orin::update", "Update download thread panicked");
    }
}

pub(super) fn stop_agent(session: &Mutex<AgentSession>) {
    let mut session = session.lock().unwrap_or_else(|poison| poison.into_inner());
    if let Err(error) = session.stop() {
        tracing::error!(%error, "Session shutdown failed");
    }
}

pub(super) fn stop_shell(session: &Mutex<Session>, deadline: Instant) {
    let mut session = session.lock().unwrap_or_else(|poison| poison.into_inner());
    end_shell(&mut session, deadline);
}

pub(super) fn end_shell(session: &mut Session, deadline: Instant) {
    if let Err(error) = session.stop_by(deadline) {
        tracing::error!(%error, "Shell shutdown failed");
    }
}

pub(super) fn save_settings(
    writer: &SettingsWriter,
    generation: u64,
    settings: &WorkspaceSettings,
) {
    // Only the log hears of it, in English.
    let written = within(Language::English, || writer.write(generation, settings));
    if let Err(refused) = written {
        tracing::error!(message = refused.said, "Final workspace save failed");
    }
}

/// Delete the folder this Orin's sessions kept their sent images in; a crash leaves it to the
/// next start.
pub(super) fn remove_images(folder: &Path) {
    match orin_agents::image_store::remove_folder(folder) {
        Ok(()) => tracing::debug!(target: "orin::exit", "Sent images deleted"),
        Err(error) => {
            tracing::warn!(target: "orin::exit", %error, path = %folder.display(), "Sent images could not be deleted; the next start tries again");
        }
    }
}

/// Delete the folder this Orin's chats worked in, every chat's folder with it; a crash leaves it
/// to the next start.
pub(super) fn remove_chats(folder: &Path) {
    match orin_agents::chat_store::remove(folder) {
        Ok(()) => tracing::debug!(target: "orin::exit", "Chat folders deleted"),
        Err(error) => {
            tracing::warn!(target: "orin::exit", %error, path = %folder.display(), "Chat folders could not be deleted; the next start tries again");
        }
    }
}

pub(super) fn restart(new_version: Relaunch) -> Step {
    Step::must_run("new version", move || match relaunch(&new_version) {
        Ok(()) => tracing::info!(target: "orin::update", "New version started"),
        // The window is gone; the new version runs the next time Orin is opened.
        Err(error) => {
            tracing::error!(target: "orin::update", %error, "New version could not be started; it runs at the next start");
        }
    })
}
