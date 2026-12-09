/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/18 10:20:00.000000
+ Revised: 	2026/12/02 16:35:33.984791
*/

//! The pieces a new window is put together from: the shared base, the account environment and
//! what startup keeps beside the components.

use crate::{
    controls::Controls,
    events::{self, Event},
    options::LaunchOptions,
    shared::Shared,
    workspace::{
        SettingsFile, WorkingAgents, Workspace,
        assembly::{Base, Components},
    },
};
use gpui::{AppContext, Context};
use orin_agents::accounts::Environment;
use orin_process::launch::{Discovery, tool_path};
use orin_settings::{SettingsStore, WorkspaceSettings};
use std::{path::PathBuf, sync::mpsc};

/// What a window keeps from its startup, beside the components it built.
pub(super) struct Retained {
    pub store: SettingsStore,
    pub settings_file: SettingsFile,
    pub receiver: mpsc::Receiver<Event>,
    /// The launch's test-driver and settings-file choices.
    pub test_driver: bool,
    pub settings_path: Option<PathBuf>,
    /// Device pixels per logical pixel when the window opened.
    pub scale_factor: f32,
}

/// The environment accounts sign in with, carrying the tool directories the settings name; a
/// test-driver run looks in no installations.
pub(super) fn account_environment(
    settings: &WorkspaceSettings,
    options: &LaunchOptions,
) -> Environment {
    let mut environment = Environment::current();
    let discovery = if options.test_driver {
        Discovery::Skipped
    } else {
        Discovery::Installations
    };
    environment.path = tool_path(&settings.tool_directories, discovery);
    environment
}

/// The shared base every component is built from, with the window's redraw wired to edits,
/// and the receiving end of the events the components send through it.
pub(super) fn new_base(
    settings: WorkspaceSettings,
    error: Option<String>,
    options: &LaunchOptions,
    cx: &mut Context<Workspace>,
) -> (Base, mpsc::Receiver<Event>) {
    let (sender, receiver) = events::channel();
    let shared = cx.new(|_| Shared::new(settings, error));
    // An edit from any component redraws the window and is saved by the shell.
    cx.observe(&shared, |view, _, cx| {
        // Choosing "Tabs in the editor" opens the selected agent's tab.
        view.follow_editor_tabs(cx);
        // Another group focused, or a file opened or closed: the next message names it.
        view.sync_open_document(cx);
        cx.notify()
    })
    .detach();
    let base = Base {
        shared,
        controls: Controls::default(),
        sender,
        test_driver: options.test_driver,
        log_path: options.log_path.clone(),
        focus: cx.focus_handle(),
    };
    (base, receiver)
}

/// The window's workspace, from the base, the components and what startup kept, before
/// anything is open or running.
#[expect(
    clippy::too_many_lines,
    reason = "one struct literal naming every field of the window; it has no seam to split at"
)]
pub(super) fn assemble(
    base: Base,
    components: Components,
    retained: Retained,
    cx: &mut Context<Workspace>,
) -> Workspace {
    Workspace {
        shared: base.shared,
        store: retained.store,
        settings_file: retained.settings_file,
        project_model: components.project_model,
        code_view: components.code_view,
        code_view_2: components.code_view_2,
        explorer: components.explorer,
        agent_list: components.agent_list,
        conversation: components.conversation,
        changes: components.changes,
        conversation_tabs: Default::default(),
        return_focus: None,
        send_saves: Default::default(),
        tab_strips: Default::default(),
        page_scrolls: Default::default(),
        hovered_tab: None,
        mission: Default::default(),
        terminal: components.terminal,
        chats: Default::default(),
        quitting: Default::default(),
        held: None,
        working_agents: WorkingAgents::Hold,
        sender: base.sender,
        receiver: retained.receiver,
        controls: base.controls,
        driver: None,
        settings_saves: Default::default(),
        recovery_notice: None,
        focus: base.focus,
        drag: None,
        moving: None,
        asked_region: None,
        settings_page: components.settings_page,
        accounts: components.accounts,
        orin_account: components.orin_account,
        menu: Default::default(),
        menu_focus: cx.focus_handle(),
        scale_factor: retained.scale_factor,
        window_title: String::new(),
        update_bar: components.update_bar,
        test_driver: retained.test_driver,
        settings_path: retained.settings_path,
    }
}
