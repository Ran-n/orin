/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/17 12:23:28.196850
+ Revised: 	2026/12/23 17:25:49.742292
*/

//! The agents: every running session, the agents on offer, their sign-ins, and which session is
//! shown. Each session's conversation is an [`AgentView`] of its own, so a layout can place it in
//! a column, a tab or a tile.
//!
//! The shell tells the list where agents start ([`AgentList::set_folder`]); the list asks the
//! shell, through [`AgentListEvent`], for what belongs to the window around it. Plain chats are
//! sessions too, listed after the project's and shown in windows of their own (`chats.rs`).

mod accounts;
mod accounts_section;
mod all_sessions;
mod carry;
#[cfg(all(test, feature = "test-support"))]
mod chat_tests;
mod chats;
mod closing;
pub mod conflicts;
#[cfg(all(test, feature = "test-support"))]
mod conflicts_tests;
mod conversation;
#[cfg(all(test, feature = "test-support"))]
mod draft_tests;
mod engines;
pub mod history;
#[cfg(all(test, feature = "test-support"))]
mod history_tests;
mod launch;
mod mentions;
mod models;
mod options;
mod order;
mod past_sessions;
mod preferences;
mod probing;
pub mod projects;
mod pulse;
pub mod rename;
#[cfg(all(test, feature = "test-support"))]
mod rename_tests;
mod reopen;
#[cfg(all(test, feature = "test-support"))]
mod reopen_tests;
mod replacement;
mod restart;
mod restore;
#[cfg(all(test, feature = "test-support"))]
mod restore_tests;
#[cfg(all(test, feature = "test-support"))]
mod session_tests;
mod session_work;
mod sessions;
mod switch_steps;
mod tabs;
#[cfg(all(test, feature = "test-support"))]
mod test_lists;
#[cfg(all(test, feature = "test-support"))]
mod tests;
mod types;
pub mod unread;
#[cfg(all(test, feature = "test-support"))]
mod unread_tests;
mod view;

pub use accounts_section::{AccountsEvent, AccountsSection};
pub use carry::{SWITCH_UNDER_WAY, WAIT_FOR_AGENT};
pub use conversation::ConversationPane;
pub use conversation::attach_chips;
pub use engines::{
    EngineState, NO_ENGINE, NOT_INSTALLED, NOT_SIGNED_IN, ORIN, Unavailable, model_name,
    session_name,
};
pub use launch::NO_CHATS_FOLDER;
pub use models::{EngineModels, MODELS_UNREAD, ModelChoice, READING_MODELS};
pub use order::display_order;
pub use restart::EngineModel;
pub use sessions::{MAX_AGENT_SESSIONS, provider_id};
pub use types::{AgentListEvent, AgentStarted, AgentTab, OptionChoice, PendingOption, ProjectLoad};
pub use view::not_installed;

use super::{
    controls::Controls,
    events::EventSender,
    shared::{Shared, SharedAccess},
    shell_data::{Menu, OpenDocument, ShellFolder},
};
use gpui::{App, Entity, EventEmitter};
use orin_agents::{
    Provider, ProviderStatus,
    accounts::{Account, Environment},
};
use std::path::PathBuf;

pub struct AgentList {
    shared: Entity<Shared>,
    controls: Controls,
    sender: EventSender,
    pub agents: Vec<AgentTab>,
    pub providers: Vec<(Provider, ProviderStatus)>,
    /// An agent is being started.
    pub launching: bool,
    /// Under the test driver, the fixture that stands in for the engines in `test_engines`.
    pub test_agent: Option<PathBuf>,
    test_engines: Vec<Provider>,
    /// Agent sign-in status; `None` until checked.
    pub accounts: Option<Vec<Account>>,
    pub accounts_checking: bool,
    /// The sign-ins were forgotten while a check ran, so its answer is from before and is
    /// checked again.
    accounts_stale: bool,
    /// The environment agents and their CLIs run in, with the user's tool folders on `PATH`.
    pub environment: Environment,
    /// Where agents start; `None` without a project.
    folder: Option<ShellFolder>,
    /// Whether the project is loading, so nothing can start yet.
    load: ProjectLoad,
    /// The menu open in the window, so its chip shows as pressed.
    open_menu: Option<Menu>,
    /// The working dots' pulse timer, running while a session works.
    pulse: pulse::Pulse,
    /// When the list was last drawn, so the pulse needn't ask for a frame another part of the
    /// window is about to draw anyway.
    drawn: Option<std::time::Instant>,
    /// How far the list is scrolled.
    scroll: gpui::ScrollHandle,
    /// The document open in the editor, which each conversation's next message names.
    open_document: Option<OpenDocument>,
    /// Each engine's models, and the probes that read them.
    models: models::ModelBook,
    /// Where chats keep their folders; `None` when there is no data folder.
    chats: Option<PathBuf>,
    /// A session waiting to be replaced by one on another engine.
    replacement: Option<replacement::Replacement>,
    /// The sessions closed in the open project, to open again.
    pub closed: reopen::ClosedSessions,
    /// The open project's past sessions.
    history: history::HistoryState,
    /// The sessions being brought back as the project opens.
    restore: restore::Restore,
    /// The session whose title is a field being typed in, when one is.
    renaming: Option<rename::Renaming>,
    /// A message for the next session of this agent to start (`conflicts.rs`).
    held_message: Option<(Provider, String)>,
    /// The sessions with news the user hasn't seen.
    unread: unread::UnreadMarks,
    /// The projects open but not shown, their sessions running.
    aside: Vec<projects::SetAside>,
    /// While work is done for one of them, its selected session (`projects.rs`).
    background: Option<usize>,
    /// The generation the window last gave the open folder: a project brought back keeps the one
    /// its sessions started with.
    told: Option<u64>,
    /// The open projects' rows as last looked at, to redraw when one says something else.
    rows: Vec<projects::ProjectRow>,
}

impl EventEmitter<AgentListEvent> for AgentList {}

impl SharedAccess for AgentList {
    fn shared(&self) -> &Entity<Shared> {
        &self.shared
    }
}

/// What an agent list is built from, gathered so the constructor takes one value.
pub struct AgentListParts {
    pub shared: Entity<Shared>,
    pub controls: Controls,
    pub sender: EventSender,
    pub providers: Vec<(Provider, ProviderStatus)>,
    pub environment: Environment,
}

impl AgentList {
    /// A list with no sessions, no folder, and nothing checked yet.
    pub fn new(parts: AgentListParts) -> Self {
        Self {
            shared: parts.shared,
            controls: parts.controls,
            sender: parts.sender,
            agents: Vec::new(),
            providers: parts.providers,
            launching: false,
            test_agent: None,
            test_engines: vec![Provider::Claude],
            accounts: None,
            accounts_checking: false,
            accounts_stale: false,
            environment: parts.environment,
            folder: None,
            load: ProjectLoad::Ready,
            open_menu: None,
            pulse: None,
            drawn: None,
            scroll: Default::default(),
            open_document: None,
            models: Default::default(),
            chats: None,
            replacement: None,
            closed: Default::default(),
            history: Default::default(),
            restore: Default::default(),
            renaming: None,
            held_message: None,
            unread: Default::default(),
            aside: Vec::new(),
            background: None,
            told: None,
            rows: Vec::new(),
        }
    }

    /// Where agents start from now on, `None` once the project is closed. A project set aside
    /// comes back with its sessions; one newly opened has its past sessions read.
    pub fn open_folder(&mut self, folder: Option<ShellFolder>, cx: &mut gpui::Context<Self>) {
        let told = folder.as_ref().map(|folder| folder.generation);
        if self.told == told {
            return;
        }
        self.told = told;
        let back = folder
            .as_ref()
            .is_some_and(|folder| self.bring_back(&folder.root, cx));
        if !back {
            self.set_folder(folder.clone());
            self.read_history(folder.as_ref(), cx);
        }
    }

    /// Where agents start from now on; `None` once the project is closed.
    pub fn set_folder(&mut self, folder: Option<ShellFolder>) {
        let generation = |folder: &Option<ShellFolder>| folder.as_ref().map(|f| f.generation);
        if generation(&self.folder) != generation(&folder) {
            // The closed sessions belong to the project they were closed in.
            self.closed.forget();
            self.restore = Default::default();
        }
        self.folder = folder;
    }

    /// Whether a project is open, so its sessions can start and its past ones be listed.
    pub fn has_project(&self) -> bool {
        self.folder.is_some()
    }

    pub fn set_loading(&mut self, load: ProjectLoad) {
        self.load = load;
    }

    pub fn set_open_menu(&mut self, menu: Option<Menu>) {
        self.open_menu = menu;
    }

    /// The project's session shown: the remembered one, or the last when that one has closed. A
    /// chat is never shown here, but in its own window.
    pub fn selected_session(&self, cx: &App) -> Option<usize> {
        let last = self.project_count().checked_sub(1)?;
        Some(self.active(cx).min(last))
    }

    pub fn select(&mut self, index: usize, cx: &mut gpui::Context<Self>) {
        self.set_active(index, cx);
        self.follow_unread(cx);
        cx.notify();
    }
}
