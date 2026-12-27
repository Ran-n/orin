/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/11 17:28:14.881191
+ Revised: 	2026/12/27 05:07:07.895984
*/

//! Apply completed operations on the GPUI thread, rejecting stale results.

mod delivery;
mod project;

use super::{
    events::{Event, SettingsRefused},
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
        } else {
            // An answer to a request since replaced; named, so an answer awaited and never
            // shown can be told from one that was dropped.
            tracing::debug!(target: "orin::desktop", event = outdated_kind(&event), "an outdated answer was dropped");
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
            Event::ChangeStats { .. } | Event::ChangeDiff { .. } | Event::ChangeDecided { .. } => {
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
            Event::ChangeDecided { generation, .. } => *generation == changes.decision_generation,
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
            Event::ChangeDecided { outcome, .. } => self
                .changes
                .update(cx, |changes, cx| changes.decided(outcome, cx)),
            other => self.dispatch_sessions(other, window, cx),
        }
    }

    /// The sessions', the updater's and the settings' events.
    fn dispatch_sessions(&mut self, event: Event, window: &mut Window, cx: &mut Context<Self>) {
        match event {
            Event::Providers { path, providers } => self.agents_found(path, providers, cx),
            Event::Accounts { path, accounts } => self.sign_ins_found(path, accounts, cx),
            Event::Agent {
                place,
                provider,
                result,
            } => self.agent_started(
                AgentStarted {
                    place,
                    provider,
                    result,
                },
                cx,
            ),
            Event::History { generation, result } => self
                .agent_list
                .update(cx, |list, cx| list.history_read(generation, result, cx)),
            Event::HistorySaved(Err(message)) => self.fail(message, cx),
            Event::HistorySaved(Ok(())) => {}
            Event::Models { provider, result } => self
                .agent_list
                .update(cx, |list, cx| list.models_probed(provider, result, cx)),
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
            other => self.dispatch_account(other, cx),
        }
    }

    /// The Orin account's events: its sign-in's answers, its profile's and its sync's.
    fn dispatch_account(&mut self, event: Event, cx: &mut Context<Self>) {
        match event {
            Event::OrinAccount {
                generation,
                outcome,
            } => self
                .orin_account
                .update(cx, |account, cx| account.answered(generation, outcome, cx)),
            Event::OrinProfile {
                generation,
                outcome,
            } => self.orin_account.update(cx, |account, cx| {
                account.profile_answered(generation, outcome, cx)
            }),
            Event::OrinSync { generation, answer } => {
                self.orin_account.update(cx, |account, cx| {
                    account.sync_answered(generation, answer, cx)
                })
            }
            // The project's and the editors' events, which `dispatch` handled.
            _ => {}
        }
    }

    /// An agent or shell session stopped; a session that could not stop cleanly is shown.
    fn session_stopped(&mut self, result: Result<(), String>, cx: &mut Context<Self>) {
        if let Err(message) = result {
            self.fail(message, cx);
        }
    }

    fn settings_saved(&mut self, result: Result<(), SettingsRefused>, cx: &mut Context<Self>) {
        self.settings_saves.state = Saving::Idle;
        match result {
            Ok(()) => self.settings_written(cx),
            Err(refused) => {
                self.settings_refused(refused, cx);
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

/// The kind of an answer [`Workspace::is_current`] can find outdated, for the log.
fn outdated_kind(event: &Event) -> &'static str {
    match event {
        Event::ProjectClosed { .. } => "project closed",
        Event::Project { .. } => "project",
        Event::Git { .. } => "git status",
        Event::Directory { .. } => "directory",
        Event::ChangeStats { .. } => "change count",
        Event::ChangeDiff { .. } => "changed file diff",
        Event::ChangeDecided { .. } => "change decision",
        Event::File { .. } => "file",
        Event::Diff { .. } => "editor diff",
        Event::FileSaved { .. } => "file saved",
        Event::FileObserved { .. } => "file observed",
        _ => "other",
    }
}

#[cfg(test)]
mod tests {
    use super::{Event, outdated_kind};

    #[test]
    fn unit_an_outdated_answer_is_named_by_its_kind() {
        let diff = Event::ChangeDiff {
            generation: 1,
            result: Ok(String::new()),
        };
        assert_eq!(outdated_kind(&diff), "changed file diff");
        let count = Event::ChangeStats {
            generation: 1,
            result: Ok(Vec::new()),
        };
        assert_eq!(outdated_kind(&count), "change count");
    }
}
