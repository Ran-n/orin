/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/18 12:53:06.738073
+ Revised: 	2026/12/23 17:25:52.853315
*/

//! The values the agent list hands out and keeps: its tabs, its pending choices, and the events
//! it asks the window for.

use super::preferences::Preferences;
use crate::{
    agent_view::AgentView,
    shell_data::{Menu, Workplace},
};
use gpui::Entity;
use orin_agents::{AgentSession, EngineSwitch, OptionTicket, Provider};
use orin_settings::SettingsSection;
use std::{
    path::PathBuf,
    sync::{Arc, Mutex},
};

pub struct AgentTab {
    pub provider: Provider,
    /// Where the session works: the open project, or a chat's own folder in a window of its own.
    pub place: Workplace,
    pub view: Entity<AgentView>,
    pub session: Arc<Mutex<AgentSession>>,
    /// Where the session is in being sent the agent's remembered choices (model, effort, mode).
    pub(super) preferences: Preferences,
    /// Choices the user made that the agent hasn't confirmed yet; remembered once it does.
    pub pending_options: Vec<PendingOption>,
    /// The conversation moving to another engine, whose session takes this one's place once
    /// ready.
    pub switch: Option<EngineSwitch>,
}

/// Whether the project is being opened or closed, so no agent can start meanwhile.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProjectLoad {
    Loading,
    Ready,
}

/// How an agent's start ended, for the place it was started in.
pub struct AgentStarted {
    pub place: Workplace,
    pub provider: Provider,
    pub result: anyhow::Result<AgentSession>,
}

/// One of a session's options (such as its model) set to a value.
#[derive(Clone, Copy, Debug)]
pub struct OptionChoice<'a> {
    pub option: &'a str,
    pub value: &'a str,
}

/// A choice sent to an agent, waiting for it to take or refuse it.
pub struct PendingOption {
    pub option: String,
    pub value: String,
    /// The change the agent's answer names.
    pub ticket: OptionTicket,
}

/// What the list asks of the window around it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AgentListEvent {
    /// A session started and is selected: make sure its column is open.
    Shown,
    /// The session with this view closed: nothing need be remembered for it.
    Closed(gpui::EntityId),
    /// A conversation linked to a project file: open it.
    OpenFile(PathBuf),
    /// An agent reported changing this file: open it once it is confirmed in the project.
    ReviewChange(PathBuf),
    /// Open or close `menu` under the control `anchor`, in the window it was pressed in.
    ToggleMenu {
        menu: Menu,
        anchor: String,
        window: gpui::WindowId,
    },
    OpenSettings(SettingsSection),
    /// A chat started in this folder: give it a window of its own.
    ChatStarted(PathBuf),
    /// The chat in this folder ended: its window goes.
    ChatEnded(PathBuf),
    /// Show this open project in place of the one shown.
    ShowProject(PathBuf),
    /// Close this open project.
    CloseProject(PathBuf),
    /// Bring the window of the chat in this folder to the front.
    ShowChat(PathBuf),
    /// Reject was confirmed on one change in the session with this view: undo it unless an
    /// unsaved tab holds its file.
    UndoChange {
        session: gpui::EntityId,
        undo: crate::agent_view::undo::ChangeUndo,
    },
    /// One change was undone in this project file.
    Reverted(PathBuf),
    /// The session with this view holds a message until the project's open documents are saved.
    SaveBeforeSend(gpui::EntityId),
}

impl AgentTab {
    /// The chat's folder, when the session is a chat rather than the project's.
    pub fn chat(&self) -> Option<&std::path::Path> {
        self.place.chat()
    }
}
