/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/11 17:27:01.254950
+ Revised: 	2026/12/27 02:22:18.511288
*/

//! Presentation state and event delivery for one native workspace window.

mod assembly;
mod chats;
mod components;
mod holding;
mod opening;
mod project_actions;
mod project_detach;
mod project_loading;
mod projects;
#[cfg(test)]
pub(crate) mod render_tests;
mod review;
mod saving;
mod send_saves;
mod session_actions;
mod startup;
mod ticking;

use super::{
    controls::Controls,
    driver::Driver,
    events::{Event, EventSender},
    regions::{RegionDrag, RegionMove},
    shared::{Shared, SharedAccess},
};
use crate::options::LaunchOptions;
use gpui::{App, Entity, FocusHandle, ScrollHandle};
use orin_agents::{Provider, ProviderStatus};
use orin_settings::{RegionId, SettingsStore, WorkspaceSettings};
use std::{path::PathBuf, sync::mpsc};

pub use holding::{Held, WorkingAgents};
pub(crate) use project_detach::CLEANUP_FAILED;
pub use saving::{SettingsFile, SettingsSaves, SettingsWriter, unread_at_start};

/// Everything resolved before the window opens, handed to the workspace in one piece.
pub struct Startup {
    pub options: LaunchOptions,
    pub store: SettingsStore,
    pub settings: WorkspaceSettings,
    pub providers: Vec<(Provider, ProviderStatus)>,
    /// Each engine's models as last read, for the model picker.
    pub models: orin_agents::ModelCache,
    /// A problem found while loading settings, shown once the window is up.
    pub error: Option<String>,
    /// The settings file is a newer Orin's.
    pub newer_data: bool,
    /// False when the existing settings file could not be read and must not be overwritten.
    pub writable: bool,
}

pub struct Workspace {
    /// Settings, the error banner and the closing flag, shared with every component.
    pub shared: Entity<Shared>,
    pub store: SettingsStore,
    /// Whether the settings file is being saved, and what Retry saving does while it isn't.
    pub settings_file: SettingsFile,
    /// The open folder: its tree, Git status and watcher.
    pub project_model: Entity<super::project_model::ProjectModel>,
    /// The open file, in its editor or as a diff.
    pub code_view: Entity<super::code_view::CodeView>,
    /// Workbench's second editor group.
    pub code_view_2: Entity<super::code_view::CodeView>,
    /// The project tree.
    pub explorer: Entity<super::explorer::Explorer>,
    /// The agent sessions, the agents on offer and their sign-ins.
    pub agent_list: Entity<super::agent_list::AgentList>,
    /// The selected session's conversation, for the conversation region.
    pub conversation: Entity<super::agent_list::ConversationPane>,
    /// The selected agent's changed files, for the review's Changes tab.
    pub changes: Entity<super::changes::ChangesView>,
    /// Workbench's conversation tabs in the editor, open this run.
    pub conversation_tabs: super::layout::ConversationTabs,
    /// Where each strip of tabs is scrolled to.
    pub tab_strips: super::layout::TabStrips,
    /// How far the pages that scroll as one are scrolled.
    pub page_scrolls: PageScrolls,
    /// The editor tab under the pointer, which shows its × even with unsaved edits.
    pub hovered_tab: Option<String>,
    /// Mission control's tiles and agent tabs.
    pub mission: super::layout::MissionState,
    /// The terminal, wherever the layout puts it.
    pub terminal: Entity<super::terminal_panel::TerminalPanel>,
    /// The chats' windows, each by its chat's folder.
    pub chats: crate::chat_window::ChatWindows,
    /// What a quit does with unsaved edits, and the cleanup it started.
    pub quitting: crate::shutdown::Quitting,
    /// What waits for the user to continue from the banner, if anything.
    pub held: Option<Held>,
    /// What closing a project does about its agents in the middle of a turn.
    pub working_agents: WorkingAgents,
    pub sender: EventSender,
    pub receiver: mpsc::Receiver<Event>,
    pub controls: Controls,
    pub driver: Option<Driver>,
    /// The settings save running on a worker, if any, and the ones after it.
    pub settings_saves: SettingsSaves,
    /// The newest recovery copy of unsaved text, while the notice about it shows.
    pub recovery_notice: Option<std::path::PathBuf>,
    pub focus: FocusHandle,
    /// The region divider or drawer edge being dragged, if any.
    pub drag: Option<RegionDrag>,
    /// The region being moved by its header, if any.
    pub moving: Option<RegionMove>,
    /// The region just asked for on a window too narrow for every one: the others step aside
    /// for it. For this run only.
    pub asked_region: Option<RegionId>,
    /// The Settings page, shown in place of the regions while open.
    pub settings_page: Entity<super::settings_page::SettingsPage>,
    /// Settings › Accounts, drawn by the agents inside the Settings page.
    pub accounts: Entity<super::agent_list::AccountsSection>,
    /// The optional Orin account: its sign-in and its requests' thread.
    pub orin_account: Entity<super::orin_account::OrinAccount>,
    /// The open drop-down menu, if any, and what a chosen row leaves behind.
    pub menu: super::menus::MenuState,
    pub menu_focus: FocusHandle,
    /// Device pixels per logical pixel, refreshed every frame for crisp image sizes.
    pub scale_factor: f32,
    /// The window title last set, so it changes only when it has to.
    pub window_title: String,
    /// The update banner and the checks behind it.
    pub update_bar: Entity<super::update_actions::UpdateBar>,
    /// This run is driven by the UI tests.
    pub test_driver: bool,
    /// Where the keyboard was before Go to the message box took it there, to go back to.
    pub return_focus: Option<FocusHandle>,
    /// The saves held messages wait for, before they go to their agents.
    pub send_saves: send_saves::SendSaves,
    /// The `--settings` file this run uses, so a restart after an update reopens it.
    pub settings_path: Option<PathBuf>,
}

/// Where the pages that scroll as one are scrolled to.
#[derive(Default)]
pub struct PageScrolls {
    pub welcome: ScrollHandle,
    pub source_control: ScrollHandle,
}

impl SharedAccess for Workspace {
    fn shared(&self) -> &Entity<Shared> {
        &self.shared
    }
}

impl Workspace {
    /// The open file has unsaved edits or a save in flight, so it must not be replaced.
    pub fn editor_busy(&self, cx: &App) -> bool {
        self.code_views()
            .iter()
            .any(|code| code.read(cx).editor_busy(cx))
    }

    /// Both editor groups' views; the second shows nothing until Workbench splits the editor.
    pub fn code_views(&self) -> [&Entity<super::code_view::CodeView>; 2] {
        [&self.code_view, &self.code_view_2]
    }

    /// Group `group`'s view.
    pub fn code_view_for(&self, group: usize) -> &Entity<super::code_view::CodeView> {
        self.code_views()[group.min(1)]
    }

    /// The group files open in and editor actions act on.
    pub fn active_group(&self, cx: &App) -> usize {
        self.settings(cx).layout.workbench.groups.active_group()
    }

    /// The view files open in and editor actions act on.
    pub fn active_code(&self, cx: &App) -> &Entity<super::code_view::CodeView> {
        self.code_view_for(self.active_group(cx))
    }
}
