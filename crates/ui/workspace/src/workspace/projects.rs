/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 17:25:40.224866
+ Revised: 	2026/12/23 17:25:40.224866
*/

//! Several projects open at once, one of them shown. Showing another sets the one shown aside: its
//! agents and terminal go on, its watcher stops, and its files are read again when it comes back.
//! Closing one stops what belongs to it; when it was the one shown, its neighbour takes its place.
//!
//! Doesn't own: opening a folder (`project_actions.rs`), or the sessions and shells set aside
//! (`agent_list::projects`, the terminal panel).

use super::{Workspace, holding::FolderChange, project_detach::Cleanup};
use crate::{
    agent_list::AgentList,
    code_view::CodeView,
    project_model::ProjectModel,
    shared::{SharedAccess, WATCH_DROP_THREAD},
};
use gpui::{App, Context};
use orin_process::launch::native_path;
use orin_settings::MAX_OPEN_PROJECTS;
use std::path::{Path, PathBuf};

const AGENT_STARTING: &str = "Wait for the agent that is starting, then close the project.";
const STILL_OPENING: &str = "Wait for the current folder to finish opening.";

impl Workspace {
    /// Set the shown project aside, its agents and terminal running, for another to be shown.
    pub(crate) fn set_project_aside(&mut self, cx: &mut Context<Self>) {
        let watch = self.project_model.update(cx, ProjectModel::forget);
        self.run_off_the_ui_thread(WATCH_DROP_THREAD, move || drop(watch), cx);
        self.agent_list.update(cx, AgentList::set_aside);
        self.terminal.update(cx, |terminal, _| terminal.set_aside());
        for code in self.code_views().map(gpui::Entity::clone) {
            code.update(cx, CodeView::forget);
        }
    }

    /// The settings go over to the project at `root`: its own tabs, folders and scroll places
    /// come back, and what the project shown before had is kept for its return.
    pub(crate) fn take_up_folder(&mut self, root: &Path, cx: &mut Context<Self>) {
        let next = native_path(root);
        let shown = self.settings(cx).project.clone();
        self.edit_settings(cx, |settings| {
            if shown.as_deref() == Some(root) {
                // The folder the settings were saved with, as Orin starts.
                settings.keep_project_open(&next);
            } else {
                settings.change_project(shown.as_deref().map(native_path).as_deref(), &next);
            }
        });
    }

    /// Close the open project at `path`, whether it is the one shown.
    pub(crate) fn close_project_at(&mut self, path: &Path, cx: &mut Context<Self>) {
        let change = if self.is_open(path, cx) {
            FolderChange::Close
        } else {
            FolderChange::CloseAside(path.to_owned())
        };
        self.request_folder_change(change, cx);
    }

    /// Why `change` can't be made now, if it can't.
    pub(super) fn change_blocked(&self, change: &FolderChange, cx: &App) -> Option<String> {
        match change {
            FolderChange::Open(path) => self
                .project_switch_blocked(cx)
                .map(str::to_owned)
                .or_else(|| self.no_room_for(path, cx)),
            FolderChange::Close => self.project_close_blocked(cx).map(str::to_owned),
            FolderChange::CloseAside(_) if self.closing(cx) => Some("Orin is closing.".to_owned()),
            FolderChange::CloseAside(_) => {
                let loading = self.project_model.read(cx).loading;
                loading.then(|| STILL_OPENING.to_owned())
            }
        }
    }

    /// Why the project shown can't be closed now, if it can't.
    pub fn project_close_blocked(&self, cx: &App) -> Option<&'static str> {
        let starting = self.agent_list.read(cx).launching;
        self.project_switch_blocked(cx)
            .or_else(|| starting.then_some(AGENT_STARTING))
    }

    /// Why no other project than those open can be opened; `path` may be one of them.
    fn no_room_for(&self, path: &Path, cx: &App) -> Option<String> {
        let settings = self.settings(cx);
        let fits = settings.has_room_for_project() || settings.is_project_open(&native_path(path));
        (!fits).then(|| {
            format!("{MAX_OPEN_PROJECTS} projects are open, the most at once. Close one first.")
        })
    }

    /// Whether `change` would cut off an agent in the middle of a turn. Showing another project
    /// stops none.
    pub(super) fn cuts_off_work(&self, change: &FolderChange, cx: &App) -> bool {
        let list = self.agent_list.read(cx);
        match change {
            FolderChange::Open(_) => false,
            FolderChange::Close => list.project_busy(cx),
            FolderChange::CloseAside(path) => list.aside_busy(path, cx),
        }
    }

    /// Close the project shown; its neighbour among those open is shown, or else Welcome.
    pub(super) fn close_shown(&mut self, cx: &mut Context<Self>) {
        let root = self.project_model.read(cx).root().map(native_path);
        let next = root
            .and_then(|root| self.edit_settings(cx, |settings| settings.close_open_project(&root)));
        let cleanup = self.detach_project(cx);
        match next {
            Some(next) => {
                self.stop_in_background(cleanup, cx);
                self.start_loading(next, cx);
            }
            None => self.close_last(cleanup, cx),
        }
    }

    /// Close the project at `path`, which isn't the one shown.
    pub(super) fn close_aside(&mut self, path: &Path, cx: &mut Context<Self>) {
        self.edit_settings(cx, |settings| settings.close_open_project(path));
        let cleanup = self.detach_aside(path, cx);
        self.stop_in_background(cleanup, cx);
        tracing::info!(target: "orin::project", "a project not shown was closed");
    }

    /// Stop what belonged to a project that was closed or left; one that won't is shown.
    fn stop_in_background(&self, cleanup: Cleanup, cx: &mut Context<Self>) {
        let sender = self.sender.clone();
        self.submit_cleanup(
            move || super::project_detach::report_cleanup(cleanup, &sender),
            cx,
        );
    }

    /// The next project with an agent that needs the user, once none further down the shown one's
    /// list does; its agent is the one it will show.
    pub(crate) fn project_needing_you_next(&mut self, cx: &mut Context<Self>) -> Option<PathBuf> {
        if self.agent_list.read(cx).needs_you_further_down(cx) {
            return None;
        }
        self.agent_list
            .update(cx, |list, cx| list.next_project_needing_you(cx))
    }

    /// A project's sessions came with it: a page of Mission control or of the editor the user is
    /// on isn't left for the one selected.
    pub(crate) fn project_shown(&mut self, cx: &mut Context<Self>) {
        if !self.settings(cx).layout.mission.showing_agent {
            self.stay_on_all_agents(cx);
        }
        let list = self.agent_list.read(cx);
        tracing::debug!(target: "orin::project", sessions = list.project_count(), "a project is shown");
    }
}
