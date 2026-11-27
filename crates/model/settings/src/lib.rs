// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/11 15:12:36.732235
//+ Revised: 	2026/11/25 19:50:54.973608
// -----------------------------------------------------------------------------

//! Versioned workspace preferences, separate from conversations and credentials.

mod model;
mod store;

pub use model::{
    AGENT_IDS, AgentsPlacement, Appearance, Arrangement, DocumentMut, DocumentState,
    DocumentsState, EditorGroups, FindSettings, Keymap, Layout, LayoutKind, MAX_AGENT_OPTION_TEXT,
    MAX_AGENT_OPTIONS, MAX_AGENTS, MAX_EXPANDED_FOLDERS, MAX_FIND_QUERY, MAX_KEY_TEXT,
    MAX_KEYMAP_OVERRIDES, MAX_KEYS_PER_ACTION, MAX_RECENT_PROJECTS, MAX_SCROLLED_FILES,
    MAX_TERMINAL_HEIGHT, MAX_TOOL_DIRECTORIES, MIN_TERMINAL_HEIGHT, MissionLayout, OpenPanels,
    Page, Region, RegionId, ReviewPane, ReviewTab, SCHEMA_VERSION, ScrolledFile, SettingsSection,
    SidebarView, SplitDirection, Squeeze, SupervisorLayout, TERMINAL_HEIGHT, TerminalDock,
    TerminalState, Theme, Updates, ViewerMode, WidthLimits, WorkbenchLayout, WorkspaceSettings,
};
pub use store::{SettingsStore, StagedSave};

#[derive(Debug, thiserror::Error)]
pub enum SettingsError {
    #[error("Workspace settings IO failed: {0}")]
    Io(#[from] std::io::Error),
    #[error("Workspace settings are not valid JSON: {0}")]
    Json(#[from] serde_json::Error),
    #[error("Workspace settings schema {0} is unsupported; the original file was preserved")]
    UnsupportedSchema(u32),
    #[error("Workspace settings contain an invalid value: {0}")]
    Invalid(&'static str),
    #[error("No user configuration directory is available")]
    NoConfigDirectory,
}
