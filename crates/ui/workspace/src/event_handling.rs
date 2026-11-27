// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/11 17:28:14.881191
//+ Revised: 	2026/11/24 07:50:34.182411
// -----------------------------------------------------------------------------

//! Apply completed operations on the GPUI thread, rejecting stale results.

mod delivery;
mod project;

use super::{
    events::Event,
    workspace::{SettingsFile, Workspace},
};
use crate::{
    agent_list::AgentStarted, project_model::Saving, shared::SharedAccess,
    terminal_panel::StartedShell, update_actions::CheckedUpdate,
};
use gpui::{App, Context, Window};

impl Workspace {
    pub fn apply_event(&mut self, event: Event, window: &mut Window, cx: &mut Context<Self>) {
        if self.is_current(&event, cx) {
            self.dispatch(event, window, cx);
        }
        cx.notify();
    }

    /// Whether the event answers the request the workspace is still waiting on.
    fn is_current(&self, event: &Event, cx: &App) -> bool {
        match event {
            Event::ProjectClosed { generation, .. }
            | Event::Project { generation, .. }
            | Event::Git { generation, .. }
            | Event::Directory { generation, .. } => {
                self.project_model.read(cx).is_current(*generation)
            }
            Event::ChangeStats { .. } | Event::ChangeDiff { .. } => {
                self.is_change_current(event, cx)
            }
            Event::File { .. }
            | Event::Diff { .. }
            | Event::FileSaved { .. }
            | Event::FileObserved { .. } => self.is_editor_current(event, cx),
            _ => true,
        }
    }

    /// Whether a change-list event answers the selected agent's current stats or diff.
    fn is_change_current(&self, event: &Event, cx: &App) -> bool {
        let changes = self.changes.read(cx);
        match event {
            Event::ChangeStats { generation, .. } => *generation == changes.stats_generation,
            Event::ChangeDiff { generation, .. } => *generation == changes.diff_generation,
            _ => true,
        }
    }

    /// Whether an editor event answers its group's current file or document.
    fn is_editor_current(&self, event: &Event, cx: &App) -> bool {
        let Some((generation, group, by_file)) = editor_generation(event) else {
            return true;
        };
        let showing = &self.code_view_for(group).read(cx).showing;
        let current = if by_file {
            showing.file_generation
        } else {
            showing.document_generation
        };
        generation == current
    }

    /// Hands the event to the component that waits for it.
    fn dispatch(&mut self, event: Event, window: &mut Window, cx: &mut Context<Self>) {
        match event {
            Event::ProjectClosed { result, .. } => self.project_closed(result, cx),
            Event::Project { result, .. } => self.project_loaded(result, cx),
            Event::Git { result, .. } => self.git_status_checked(*result, cx),
            Event::Directory { path, result, .. } => self.directory_read(path, result, cx),
            Event::File { group, result, .. } => self.group_file_loaded(group, result, cx),
            Event::Diff { group, result, .. } => self.group_diff_loaded(group, result, cx),
            Event::FileSaved { group, result, .. } => self.group_file_saved(group, result, cx),
            Event::FileObserved { group, result, .. } => self.group_observed(group, result, cx),
            Event::ChangeStats { result, .. } => self.change_stats_loaded(result, cx),
            Event::ChangeDiff { result, .. } => self.change_diff_loaded(result, cx),
            Event::Providers { path, providers } => self.agents_found(path, providers, cx),
            Event::Accounts { path, accounts } => self.sign_ins_found(path, accounts, cx),
            Event::Agent {
                generation,
                provider,
                result,
            } => self.agent_started(
                AgentStarted {
                    generation,
                    provider,
                    result,
                },
                cx,
            ),
            Event::Shell { generation, result } => {
                self.shell_started(StartedShell { generation, result }, window, cx)
            }
            Event::UpdateChecked { manual, status, at } => {
                let kind = manual.into();
                self.update_check_finished(CheckedUpdate { kind, status, at }, cx)
            }
            Event::UpdateProgress { read, total } => self.update_downloading(read, total, cx),
            Event::UpdateInstalled(result) => self.update_installed(result, cx),
            Event::RecoveryChecked(newest) => self.recovery_checked(newest, cx),
            Event::Stopped(result) => self.session_stopped(result, cx),
            Event::Saved(result) => self.settings_saved(result, cx),
            Event::SettingsReread(result) => self.settings_reread(*result, cx),
        }
    }

    /// An agent or shell session stopped; a session that could not stop cleanly is shown.
    fn session_stopped(&mut self, result: Result<(), String>, cx: &mut Context<Self>) {
        if let Err(message) = result {
            self.fail(message, cx);
        }
    }

    fn settings_saved(&mut self, result: Result<(), String>, cx: &mut Context<Self>) {
        self.settings_saves.state = Saving::Idle;
        match result {
            Ok(()) => self.settings_written(cx),
            Err(message) => {
                self.fail(message, cx);
                self.settings_file = SettingsFile::SaveFailed;
            }
        }
    }
}

/// The generation an editor event carries, its group, and whether it counts the file (true) or
/// the document (false). Other events carry none.
fn editor_generation(event: &Event) -> Option<(u64, usize, bool)> {
    match event {
        Event::File {
            generation, group, ..
        }
        | Event::Diff {
            generation, group, ..
        } => Some((*generation, *group, true)),
        Event::FileSaved {
            generation, group, ..
        }
        | Event::FileObserved {
            generation, group, ..
        } => Some((*generation, *group, false)),
        _ => None,
    }
}
