/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 17:25:39.219623
+ Revised: 	2026/12/23 17:25:39.219623
*/

//! The projects open beside the one shown. Showing another project sets the sessions of the one
//! left aside, with all that is kept of them (its history, the sessions still to bring back, its
//! closed and unread ones); they go on running, and come back as they were when it is shown again.
//!
//! What a session needs from the list on each poll, and what a start or a history read brings, is
//! done for a project set aside by the same code as for the one shown: `in_background` puts its
//! state in the list's fields for as long as that takes.
//!
//! Doesn't own: which projects are open (`WorkspaceSettings::open_projects`), or how they are
//! listed (`rows.rs`, `view.rs`).

mod rows;
#[cfg(all(test, feature = "test-support"))]
mod tests;

pub use rows::{ProjectRow, ProjectState};

use super::{
    AgentList, AgentTab, all_sessions::is_busy, all_sessions::sessions_of, history::HistoryState,
    reopen::ClosedSessions, restore::Restore, unread::UnreadMarks,
};
use crate::{
    agent_view::AgentView,
    shared::SharedAccess,
    shell_data::{ShellFolder, Workplace},
};
use gpui::{App, Context, Entity, EntityId};
use orin_agents::{AgentSession, Provider, history::History};
use orin_process::launch::native_path;
use std::{
    path::Path,
    sync::{Arc, Mutex},
};

/// A project open but not shown: its sessions and what is kept of them.
pub(super) struct SetAside {
    /// The folder with the generation its sessions were started for, which stays theirs.
    folder: Option<ShellFolder>,
    tabs: Vec<AgentTab>,
    closed: ClosedSessions,
    history: HistoryState,
    restore: Restore,
    held_message: Option<(Provider, String)>,
    unread: UnreadMarks,
    /// Its session shown when it is shown again.
    selected: usize,
}

/// Whether `one` and `other` name the same folder, however each was written.
pub(super) fn same_folder(one: &Path, other: &Path) -> bool {
    native_path(one) == native_path(other)
}

impl SetAside {
    fn is_at(&self, root: &Path) -> bool {
        self.folder
            .as_ref()
            .is_some_and(|folder| same_folder(&folder.root, root))
    }

    fn has_generation(&self, generation: u64) -> bool {
        self.folder
            .as_ref()
            .is_some_and(|folder| folder.generation == generation)
    }
}

impl AgentList {
    /// Set the shown project's sessions aside, running, before another project is shown. A title
    /// being typed is dropped with its field.
    pub fn set_aside(&mut self, cx: &mut Context<Self>) {
        if self.folder.is_none() {
            return;
        }
        self.renaming = None;
        let count = self.project_count();
        let tabs: Vec<AgentTab> = self.agents.drain(..count).collect();
        for tab in &tabs {
            // The file open in the project shown next is not theirs to send.
            tab.view
                .update(cx, |view, cx| view.set_open_document(None, cx));
        }
        let selected = self.active(cx);
        let history = self.history.for_another_project();
        tracing::info!(target: "orin::agents", sessions = tabs.len(), "a project's sessions go on in the background");
        self.aside.push(SetAside {
            folder: self.folder.take(),
            tabs,
            closed: std::mem::take(&mut self.closed),
            history: std::mem::replace(&mut self.history, history),
            restore: std::mem::take(&mut self.restore),
            held_message: self.held_message.take(),
            unread: std::mem::take(&mut self.unread),
            selected,
        });
        self.told = None;
        cx.notify();
    }

    /// Show the project at `root` again as it was set aside; `false` when it isn't one of those.
    pub(super) fn bring_back(&mut self, root: &Path, cx: &mut Context<Self>) -> bool {
        let Some(place) = self.aside.iter().position(|project| project.is_at(root)) else {
            return false;
        };
        let project = self.aside.remove(place);
        self.folder = project.folder;
        self.closed = project.closed;
        self.history = project.history;
        self.restore = project.restore;
        self.held_message = project.held_message;
        self.unread = project.unread;
        for tab in &project.tabs {
            let document = self.open_document();
            tab.view.update(cx, |view, cx| {
                view.set_open_document(document, cx);
                // Its files were not watched meanwhile.
                view.project_files_changed(cx);
            });
        }
        self.agents.splice(0..0, project.tabs);
        self.set_active(project.selected, cx);
        self.follow_unread(cx);
        self.restore_next(cx);
        cx.notify();
        true
    }

    /// Do `run` for the project set aside at `place`, as if it were the one shown: its sessions
    /// alone are in the list meanwhile, and its selection is kept apart from the settings'.
    pub(super) fn in_background<R>(
        &mut self,
        place: usize,
        cx: &mut Context<Self>,
        run: impl FnOnce(&mut Self, &mut Context<Self>) -> R,
    ) -> R {
        let mut project = self.aside.remove(place);
        let chats = self.agents.split_off(self.project_count());
        self.exchange(&mut project);
        self.background = Some(project.selected);
        let result = run(self, cx);
        project.selected = self.background.take().unwrap_or_default();
        self.exchange(&mut project);
        self.agents.extend(chats);
        self.aside.insert(place, project);
        result
    }

    /// The list's project state and `project`'s take each other's place.
    fn exchange(&mut self, project: &mut SetAside) {
        std::mem::swap(&mut self.folder, &mut project.folder);
        std::mem::swap(&mut self.agents, &mut project.tabs);
        std::mem::swap(&mut self.closed, &mut project.closed);
        std::mem::swap(&mut self.history, &mut project.history);
        std::mem::swap(&mut self.restore, &mut project.restore);
        std::mem::swap(&mut self.held_message, &mut project.held_message);
        std::mem::swap(&mut self.unread, &mut project.unread);
    }

    /// Whether what runs now is for a project set aside, so nothing of it reaches the window.
    pub(super) fn is_in_background(&self) -> bool {
        self.background.is_some()
    }

    /// The place among those set aside of the project a session was started for.
    pub(super) fn aside_of(&self, place: &Workplace) -> Option<usize> {
        match place {
            Workplace::Project(folder) => self.aside_with(folder.generation),
            Workplace::Chat(_) => None,
        }
    }

    /// The place of the project set aside whose sessions carry `generation`.
    pub(super) fn aside_with(&self, generation: u64) -> Option<usize> {
        self.aside
            .iter()
            .position(|project| project.has_generation(generation))
    }

    /// Do `run` for every project set aside.
    pub(super) fn for_each_aside(
        &mut self,
        cx: &mut Context<Self>,
        mut run: impl FnMut(&mut Self, &mut Context<Self>),
    ) {
        for place in 0..self.aside.len() {
            self.in_background(place, cx, &mut run);
        }
    }

    /// The selected session's place: the settings', or for a project set aside its own.
    pub(super) fn active(&self, cx: &App) -> usize {
        self.background
            .unwrap_or_else(|| self.settings(cx).active_session)
    }

    pub(super) fn set_active(&mut self, index: usize, cx: &mut Context<Self>) {
        match &mut self.background {
            Some(selected) => *selected = index,
            None => self.edit_settings(cx, |settings| settings.active_session = index),
        }
    }

    /// The tabs of every project set aside.
    pub(super) fn aside_tabs(&self) -> impl Iterator<Item = &AgentTab> {
        self.aside.iter().flat_map(|project| &project.tabs)
    }

    /// Every session's tab: the shown project's, the chats' and those of projects set aside.
    pub fn every_tab(&self) -> impl Iterator<Item = &AgentTab> {
        self.agents.iter().chain(self.aside_tabs())
    }

    /// The conversation whose entity is `view`, in whichever project it is.
    pub fn view_of(&self, view: EntityId) -> Option<Entity<AgentView>> {
        self.every_tab()
            .find(|tab| tab.view.entity_id() == view)
            .map(|tab| tab.view.clone())
    }

    /// Whether the conversation `view` belongs to a project set aside.
    pub fn is_aside(&self, view: EntityId) -> bool {
        self.aside_tabs().any(|tab| tab.view.entity_id() == view)
    }

    /// Whether an agent of the project at `root`, set aside, is in the middle of a turn.
    pub fn aside_busy(&self, root: &Path, cx: &App) -> bool {
        let project = self.aside.iter().find(|project| project.is_at(root));
        project.is_some_and(|project| project.tabs.iter().any(|tab| is_busy(tab, cx)))
    }

    /// Take out the project set aside at `root`: its sessions to stop, and its history with those
    /// open now, to save.
    pub fn detach_aside(
        &mut self,
        root: &Path,
        cx: &mut Context<Self>,
    ) -> (Vec<Arc<Mutex<AgentSession>>>, Option<History>) {
        let Some(place) = self.aside.iter().position(|project| project.is_at(root)) else {
            return (Vec::new(), None);
        };
        let history = self.in_background(place, cx, |list, cx| list.history_at_close(cx));
        let project = self.aside.remove(place);
        cx.notify();
        (sessions_of(&project.tabs), history)
    }

    /// Every open project's history as Orin quits, each with its sessions open now.
    pub fn histories_at_close(&mut self, cx: &mut Context<Self>) -> Vec<History> {
        let mut histories: Vec<History> = self.history_at_close(cx).into_iter().collect();
        self.for_each_aside(cx, |list, cx| histories.extend(list.history_at_close(cx)));
        histories
    }
}
