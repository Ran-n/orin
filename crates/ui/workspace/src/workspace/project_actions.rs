/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/11 17:28:14.881191
+ Revised: 	2026/12/23 17:25:59.927150
*/

//! Opening and closing the project folder, away from the UI thread.

use super::{
    holding::{FolderChange, Held, WorkingAgents},
    project_detach::{Cleanup, run_cleanup},
};
use crate::agent_list::ProjectLoad as LoadState;
use crate::shared::SharedAccess;
use crate::{
    events::{Event, EventSender, ProjectLoad},
    folders::{Picked, pick_folder},
    project_errors::answered,
    workspace::Workspace,
};
use gpui::{App, Context, Window};
use orin_process::launch::native_path;
use orin_project::{Project, ProjectError, ProjectWatch};
use std::path::{Path, PathBuf};

const PICKER_FAILED: &str =
    "The folder picker could not open. Try again or start Orin with --project PATH.";

/// Loads `path` on a worker and hands the result back for `generation`.
fn send_loaded(path: &Path, generation: u64, sender: &EventSender) {
    let result = answered("open", path, || load_project(path));
    if sender.send(Event::Project { generation, result }).is_err() {
        tracing::debug!("Workspace closed during project open");
    }
}

/// Open `path` with its root listing and a watcher. The folder already open is left only once
/// this has worked, so a folder that can't be opened costs nothing.
fn load_project(path: &Path) -> Result<ProjectLoad, ProjectError> {
    let project = Project::open(path)?;
    let entries = project.list_dir(Path::new(""))?;
    let watch = ProjectWatch::new(project.root());
    Ok((project, entries, watch))
}

/// Stops what belonged to the folder just closed and reports it for `generation`.
fn send_closed(cleanup: Cleanup, generation: u64, sender: &EventSender) {
    let result = run_cleanup(cleanup);
    let closed = Event::ProjectClosed { generation, result };
    if sender.send(closed).is_err() {
        tracing::debug!(target: "orin::project", "Workspace closed during project cleanup");
    }
}

impl Workspace {
    pub fn pick_project(&mut self, _window: &mut Window, cx: &mut Context<Self>) {
        // The shortcut works everywhere; don't ask for a folder that would then be refused.
        if self.refuse_project_change(cx) {
            return;
        }
        let picked = pick_folder("Open project", cx);
        cx.spawn(async move |view, cx| {
            let picked = picked.await;
            let delivered = view.update(cx, |view, cx| view.project_picked(picked, cx));
            if let Err(error) = delivered {
                tracing::debug!(target: "orin::project", %error, "Workspace closed before the folder picker answered");
            }
        })
        .detach();
    }

    /// Open the chosen folder; `None` when the picker was cancelled.
    fn project_picked(&mut self, picked: Picked, cx: &mut Context<Self>) {
        match picked {
            Ok(Some(path)) => self.open_project(path, cx),
            Ok(None) => {}
            Err(result) => {
                tracing::warn!(result, "Project picker failed");
                self.fail(PICKER_FAILED, cx);
                cx.notify();
            }
        }
    }

    /// Why another folder can't be opened now, if it can't. Every Open control is disabled with
    /// this as its tooltip, and `open_project` refuses with it, so the two never disagree.
    pub fn project_switch_blocked(&self, cx: &App) -> Option<&'static str> {
        if self.closing(cx) {
            Some("Orin is closing.")
        } else if self.editor_busy(cx) {
            Some("Save or reload the edited file before changing projects.")
        } else if self.project_model.read(cx).loading {
            Some("Wait for the current folder to finish opening.")
        } else {
            None
        }
    }

    /// Open controls are live when no folder is loading and nothing blocks a switch.
    pub fn can_open_project(&self, cx: &App) -> bool {
        !self.project_model.read(cx).loading && self.project_switch_blocked(cx).is_none()
    }

    /// Show why the folder can't change now; `true` when it can't.
    fn refuse_project_change(&mut self, cx: &mut Context<Self>) -> bool {
        let reason = self.project_switch_blocked(cx).map(str::to_owned);
        self.refuse_with(reason, cx)
    }

    /// Show `reason`, when there is one; `true` when there is.
    fn refuse_with(&mut self, reason: Option<String>, cx: &mut Context<Self>) -> bool {
        let Some(reason) = reason else {
            return false;
        };
        tracing::info!(target: "orin::project", reason, "Project change refused");
        self.fail(reason, cx);
        cx.notify();
        true
    }

    pub fn open_project(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        self.request_folder_change(FolderChange::Open(path), cx);
    }

    pub fn close_project(&mut self, cx: &mut Context<Self>) {
        self.request_folder_change(FolderChange::Close, cx);
    }

    /// Change the folder unless something blocks it. Closing a project with a working agent waits
    /// until the user continues from the banner, since its turn would be lost.
    pub(super) fn request_folder_change(&mut self, change: FolderChange, cx: &mut Context<Self>) {
        let agents = std::mem::replace(&mut self.working_agents, WorkingAgents::Hold);
        if self.refuse_with(self.change_blocked(&change, cx), cx) {
            return;
        }
        if matches!(&change, FolderChange::Open(path) if self.is_open(path, cx)) {
            return self.keep_folder(cx);
        }
        if agents == WorkingAgents::Hold && self.cuts_off_work(&change, cx) {
            self.hold(Held::FolderChange(change), cx);
        } else {
            self.change_folder(change, cx);
        }
    }

    /// Whether `path` is the open folder's, as Recent and the picker write it.
    pub fn is_open(&self, path: &Path, cx: &App) -> bool {
        let root = self.project_model.read(cx).root();
        root.is_some_and(|root| native_path(root) == native_path(path))
    }

    /// The folder asked for is the open one: nothing in it stops or closes, and it is read again.
    pub(crate) fn keep_folder(&mut self, cx: &mut Context<Self>) {
        tracing::info!(target: "orin::project", "the open folder was asked for again");
        self.refresh_project(cx);
        cx.notify();
    }

    /// Open or close the folder now.
    fn change_folder(&mut self, change: FolderChange, cx: &mut Context<Self>) {
        match change {
            FolderChange::Open(path) => self.start_loading(path, cx),
            FolderChange::Close => self.close_shown(cx),
            FolderChange::CloseAside(path) => self.close_aside(&path, cx),
        }
        cx.notify();
    }

    pub(super) fn start_loading(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        // The notice that nothing is being saved outlives opening a folder.
        if self.settings_file.writable() {
            self.clear_error(cx);
        }
        let generation = self.project_model.read(cx).generation;
        let sender = self.sender.clone();
        let loading = self.submit(move || send_loaded(&path, generation, &sender), cx);
        if loading {
            self.set_loading(LoadState::Loading, cx);
        } else {
            self.set_loading(LoadState::Ready, cx);
        }
    }

    /// The last open project was taken out of the window: stop what `cleanup` holds of it.
    pub(super) fn close_last(&mut self, cleanup: Cleanup, cx: &mut Context<Self>) {
        let sender = self.sender.clone();
        let generation = self.project_model.read(cx).generation;
        self.set_loading(LoadState::Loading, cx);
        self.submit_cleanup(move || send_closed(cleanup, generation, &sender), cx);
    }
}
