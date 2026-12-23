/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/11 15:12:36.872262
+ Revised: 	2026/12/23 17:25:48.793976
*/

//! Stable schema for workspace choices that survive restarts.

mod account;
mod agent_chat;
mod agent_launch;
mod agents;
mod appearance;
mod arrangement;
mod document;
mod editor_groups;
mod find;
mod keymap;
mod layout;
mod lenient;
mod migrate;
mod mission;
mod newest;
mod open_projects;
mod pages;
mod region;
mod review_pane;
mod savable;
mod scrolled;
mod supervisor;
mod updates;
mod validate;
mod viewer;
mod window_place;
mod workbench;
mod workspace;

pub use account::{AccountSettings, MAX_ACCOUNT_NAME, MAX_DISPLAY_NAME, MAX_SYNCED_DOCUMENT};
pub use agent_chat::{
    AfterRestart, AgentChat, BeforeSend, ContextFrom, ConversationView, EscapeKey, HistoryAge,
    MessageTimes, PinPrompt, SendKey, SendScroll,
};
pub use agent_launch::{
    AgentLaunch, LaunchVariable, MAX_LAUNCH_TEXT, MAX_LAUNCH_VARIABLES, NOT_A_NAME, PATH_REFUSED,
    name_problem,
};
pub use agents::AGENT_IDS;
pub use appearance::{Appearance, Theme};
pub use arrangement::{Arrangement, DocumentsState, OpenPanels, Squeeze, TerminalState};
pub use document::{DocumentMut, DocumentState};
pub use find::{FindSettings, MAX_FIND_QUERY};
pub use keymap::{Keymap, MAX_KEY_TEXT, MAX_KEYMAP_OVERRIDES, MAX_KEYS_PER_ACTION};
pub use layout::{Layout, LayoutKind, MAX_TERMINAL_HEIGHT, MIN_TERMINAL_HEIGHT, TERMINAL_HEIGHT};
pub use mission::MissionLayout;
pub use open_projects::{FolderState, MAX_OPEN_PROJECTS, OpenProject};
pub use pages::{Page, SettingsSection};
pub use region::{Region, RegionId, ReviewTab, TerminalDock, WidthLimits};
pub use review_pane::ReviewPane;
pub use scrolled::{MAX_SCROLLED_FILES, ScrolledFile};
pub use supervisor::SupervisorLayout;
pub use updates::Updates;
pub use validate::MAX_TOOL_DIRECTORIES;
pub use viewer::ViewerMode;
pub use window_place::WindowPlace;
pub use workbench::{AgentsPlacement, EditorGroups, SidebarView, SplitDirection, WorkbenchLayout};
pub use workspace::{
    MAX_AGENT_OPTION_TEXT, MAX_AGENT_OPTIONS, MAX_AGENTS, MAX_EXPANDED_FOLDERS,
    MAX_RECENT_PROJECTS, WorkspaceSettings,
};

pub const SCHEMA_VERSION: u32 = 3;
