// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/21 19:21:50.814394
//+ Revised: 	2026/11/24 07:50:34.309387
// -----------------------------------------------------------------------------

//! Handing each finished operation to the component that waits for it: the project model, an
//! editor group, the changes, the agents, the terminal and the update bar.

use crate::{
    agent_list::AgentStarted, code_view::CodeView, terminal_panel::StartedShell,
    update_actions::CheckedUpdate, workspace::Workspace,
};
use gpui::{Context, Window};
use orin_agents::{Provider, ProviderStatus, accounts::Account};
use orin_project::{ChangedFile, Entry, FileContent, GitStatus, ProjectError};
use orin_update::release::UpdateError;
use semver::Version;
use std::{ffi::OsString, path::PathBuf};

impl Workspace {
    pub(super) fn git_status_checked(
        &mut self,
        result: Result<Option<GitStatus>, ProjectError>,
        cx: &mut Context<Self>,
    ) {
        self.project_model
            .update(cx, |model, cx| model.git_checked(result, cx));
    }

    pub(super) fn directory_read(
        &mut self,
        path: PathBuf,
        result: Result<Vec<Entry>, ProjectError>,
        cx: &mut Context<Self>,
    ) {
        self.project_model
            .update(cx, |model, cx| model.directory_listed(path, result, cx));
    }

    /// Runs `update` on editor group `group`'s view.
    fn update_group(
        &mut self,
        group: usize,
        update: impl FnOnce(&mut CodeView, &mut Context<CodeView>),
        cx: &mut Context<Self>,
    ) {
        self.code_view_for(group).clone().update(cx, update);
    }

    pub(super) fn group_file_loaded(
        &mut self,
        group: usize,
        result: Result<FileContent, ProjectError>,
        cx: &mut Context<Self>,
    ) {
        self.update_group(group, |code, cx| code.file_loaded(result, cx), cx);
    }

    pub(crate) fn group_diff_loaded(
        &mut self,
        group: usize,
        result: Result<String, ProjectError>,
        cx: &mut Context<Self>,
    ) {
        self.update_group(group, |code, cx| code.diff_loaded(result, cx), cx);
    }

    pub(super) fn group_file_saved(
        &mut self,
        group: usize,
        result: Result<FileContent, ProjectError>,
        cx: &mut Context<Self>,
    ) {
        self.update_group(group, |code, cx| code.file_saved(result, cx), cx);
    }

    pub(super) fn group_observed(
        &mut self,
        group: usize,
        result: Result<FileContent, ProjectError>,
        cx: &mut Context<Self>,
    ) {
        self.update_group(group, |code, cx| code.observed_file(result, cx), cx);
    }

    pub(super) fn change_stats_loaded(
        &mut self,
        result: Result<Vec<ChangedFile>, ProjectError>,
        cx: &mut Context<Self>,
    ) {
        self.changes
            .update(cx, |changes, cx| changes.stats_loaded(result, cx));
    }

    pub(super) fn change_diff_loaded(
        &mut self,
        result: Result<String, ProjectError>,
        cx: &mut Context<Self>,
    ) {
        self.changes
            .update(cx, |changes, cx| changes.diff_loaded(result, cx));
    }

    pub(super) fn agents_found(
        &mut self,
        path: Option<OsString>,
        providers: Vec<(Provider, ProviderStatus)>,
        cx: &mut Context<Self>,
    ) {
        self.agent_list
            .update(cx, |list, cx| list.providers_found(path, providers, cx));
    }

    pub(super) fn sign_ins_found(
        &mut self,
        path: Option<OsString>,
        accounts: Vec<Account>,
        cx: &mut Context<Self>,
    ) {
        self.agent_list
            .update(cx, |list, cx| list.accounts_found(path, accounts, cx));
    }

    pub(super) fn agent_started(&mut self, started: AgentStarted, cx: &mut Context<Self>) {
        self.agent_list
            .update(cx, |list, cx| list.agent_ready(started, cx));
    }

    pub(super) fn shell_started(
        &mut self,
        started: StartedShell,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.terminal
            .update(cx, |terminal, cx| terminal.shell_ready(started, window, cx));
    }

    pub(super) fn update_check_finished(&mut self, checked: CheckedUpdate, cx: &mut Context<Self>) {
        self.update_bar
            .update(cx, |bar, cx| bar.update_checked(checked, cx));
    }

    pub(super) fn update_downloading(
        &mut self,
        read: u64,
        total: Option<u64>,
        cx: &mut Context<Self>,
    ) {
        self.update_bar
            .update(cx, |bar, cx| bar.update_progress(read, total, cx));
    }

    /// The downloaded update was put in place, or why it wasn't.
    pub(super) fn update_installed(
        &mut self,
        result: Result<(Version, PathBuf), UpdateError>,
        cx: &mut Context<Self>,
    ) {
        self.update_bar
            .update(cx, |bar, cx| bar.update_installed(result, cx));
    }
}
