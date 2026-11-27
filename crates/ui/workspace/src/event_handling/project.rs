// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/15 23:51:56.038204
//+ Revised: 	2026/11/27 02:29:55.832196
// -----------------------------------------------------------------------------

//! Apply the results of opening and closing the project folder.

use crate::agent_list::ProjectLoad as LoadState;
use crate::{
    code_view::CodeView,
    events::{Event, EventSender, ProjectLoad},
    shared::{SharedAccess, WATCH_DROP_THREAD},
    terminal_panel::TerminalPanel,
    workspace::{Cleanup, FolderChange, Held, WorkingAgents, Workspace, run_cleanup},
};
use gpui::Context;
use orin_project::{Entry, Project, ProjectError, ProjectWatch};
use orin_settings::{Page, WorkspaceSettings};
use std::path::{Path, PathBuf};

const CLEANUP_FAILED: &str =
    "The previous sessions could not stop cleanly. Close Orin before starting more work.";
const SWITCH_REFUSED: &str = "Save or reload the edited file, then open the other folder again.";

/// Stops what belonged to the folder just left; a session that would not stop is shown.
fn report_cleanup(cleanup: Cleanup, sender: &EventSender) {
    let Err(error) = run_cleanup(cleanup) else {
        return;
    };
    tracing::error!(%error, "Project cleanup failed");
    let failed = Event::Stopped(Err(CLEANUP_FAILED.into()));
    if sender.send(failed).is_err() {
        tracing::debug!(target: "orin::project", "Workspace closed during project cleanup");
    }
}

impl Workspace {
    pub(super) fn project_closed(&mut self, result: std::io::Result<()>, cx: &mut Context<Self>) {
        self.set_loading(LoadState::Ready, cx);
        if let Err(error) = result {
            tracing::error!(%error, "Project cleanup failed");
            self.fail(CLEANUP_FAILED, cx);
        }
    }

    pub(crate) fn project_loaded(
        &mut self,
        result: Result<ProjectLoad, ProjectError>,
        cx: &mut Context<Self>,
    ) {
        self.set_loading(LoadState::Ready, cx);
        // Once Orin quits the open folder's sessions are being stopped: no folder replaces it.
        if self.closing(cx) {
            if let Ok((_, _, watch)) = result {
                self.drop_watch(watch, cx);
            }
            return;
        }
        let agents = std::mem::replace(&mut self.working_agents, WorkingAgents::Hold);
        match result {
            // Reached by another path than the one it was opened by.
            Ok((project, _, watch))
                if self.project_model.read(cx).root() == Some(project.root()) =>
            {
                self.drop_watch(watch, cx);
                self.keep_folder(cx);
            }
            // Edits made while another folder was loading must not be dropped.
            Ok((_, _, watch)) if self.editor_busy(cx) => {
                tracing::warn!(target: "orin::project", "Project switch refused: the open file has unsaved edits");
                self.drop_watch(watch, cx);
                self.fail(SWITCH_REFUSED, cx);
            }
            // Nor the turn of an agent that started working meanwhile.
            Ok((project, _, watch))
                if agents == WorkingAgents::Hold && self.agent_list.read(cx).busy(cx) =>
            {
                self.drop_watch(watch, cx);
                let open = FolderChange::Open(project.root().to_owned());
                self.hold(Held::FolderChange(open), cx);
            }
            Ok(loaded) => self.switch_project(loaded, cx),
            Err(error) => self.project_failed(error, cx),
        }
    }

    /// Leave the open folder, now that the other one is known to open, and show the new one.
    fn switch_project(&mut self, loaded: ProjectLoad, cx: &mut Context<Self>) {
        let (project, entries, watch) = loaded;
        if self.project_model.read(cx).project.is_some() {
            let cleanup = self.detach_project(cx);
            let sender = self.sender.clone();
            self.submit_cleanup(move || report_cleanup(cleanup, &sender), cx);
        }
        self.project_model
            .update(cx, |model, cx| model.replace_watch(watch, cx));
        self.project_ready(project, entries, cx)
    }

    /// Drop a watcher that won't be used, off the UI thread.
    fn drop_watch(&self, watch: Result<ProjectWatch, ProjectError>, cx: &mut Context<Self>) {
        self.run_off_the_ui_thread(WATCH_DROP_THREAD, move || drop(watch), cx);
    }

    fn project_failed(&mut self, error: ProjectError, cx: &mut Context<Self>) {
        if self.project_model.read(cx).project.is_none() {
            self.shared.as_mut(cx).settings.page = Some(Page::Welcome);
        }
        self.show_project_error(&error, cx)
    }

    fn project_ready(&mut self, project: Project, entries: Vec<Entry>, cx: &mut Context<Self>) {
        let root = project.root().to_owned();
        self.forget_other_project(&root, cx);
        for code in self.code_views().map(gpui::Entity::clone) {
            code.update(cx, CodeView::close_idle_editor);
        }
        self.remember_open_project(root, cx);
        self.project_model
            .update(cx, |model, cx| model.open(project, entries, cx));
        self.sync_project_folder(cx);
        for code in self.code_views().map(gpui::Entity::clone) {
            code.update(cx, CodeView::load_selected_file);
        }
        self.terminal.update(cx, TerminalPanel::autostart);
        self.changed(cx);
    }

    /// What was open and expanded belongs to the folder it was remembered for.
    fn forget_other_project(&mut self, root: &Path, cx: &mut Context<Self>) {
        if self.settings(cx).project.as_deref() == Some(root) {
            return;
        }
        self.edit_settings(cx, WorkspaceSettings::forget_folder);
    }

    fn remember_open_project(&mut self, root: PathBuf, cx: &mut Context<Self>) {
        self.edit_settings(cx, |settings| {
            settings.remember_project(&orin_process::launch::native_path(&root));
            if settings.page == Some(Page::Welcome) {
                settings.page = None;
            }
            settings.project = Some(root);
        });
    }
}
