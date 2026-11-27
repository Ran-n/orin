// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 12:53:06.738073
//+ Revised: 	2026/11/24 07:48:37.916010
// -----------------------------------------------------------------------------

//! The values the agent list hands out and keeps: its tabs, its pending choices, and the events
//! it asks the window for.

use super::preferences::Preferences;
use crate::{agent_view::AgentView, shell_data::Menu};
use gpui::Entity;
use orin_agents::{AgentSession, OptionTicket, Provider};
use orin_settings::SettingsSection;
use std::{
    path::PathBuf,
    sync::{Arc, Mutex},
};

pub struct AgentTab {
    pub provider: Provider,
    pub view: Entity<AgentView>,
    pub session: Arc<Mutex<AgentSession>>,
    /// Where the session is in being sent the agent's remembered choices (model, effort, mode).
    pub(super) preferences: Preferences,
    /// Choices the user made that the agent hasn't confirmed yet; remembered once it does.
    pub pending_options: Vec<PendingOption>,
}

/// Whether the project is being opened or closed, so no agent can start meanwhile.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProjectLoad {
    Loading,
    Ready,
}

/// How an agent's start ended, for the folder of `generation`.
pub struct AgentStarted {
    pub generation: u64,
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
    /// Open or close `menu` under the control `anchor`.
    ToggleMenu {
        menu: Menu,
        anchor: String,
    },
    OpenSettings(SettingsSection),
}
