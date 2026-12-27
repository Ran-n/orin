/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/11 15:12:36.732235
+ Revised: 	2026/12/27 03:49:34.408504
*/

//! Versioned workspace preferences, separate from conversations and credentials.

mod model;
mod store;
mod texts;

pub use model::{
    AGENT_IDS, AccountSettings, AfterRestart, AgentChat, AgentLaunch, AgentsPlacement, Appearance,
    Arrangement, BeforeSend, ContextFrom, ConversationView, DocumentMut, DocumentState,
    DocumentsState, EditorGroups, EscapeKey, FindSettings, FolderState, HistoryAge, Keymap,
    LaunchVariable, Layout, LayoutKind, MAX_ACCOUNT_NAME, MAX_AGENT_OPTION_TEXT, MAX_AGENT_OPTIONS,
    MAX_AGENTS, MAX_DISPLAY_NAME, MAX_EXPANDED_FOLDERS, MAX_FIND_QUERY, MAX_KEY_TEXT,
    MAX_KEYMAP_OVERRIDES, MAX_KEYS_PER_ACTION, MAX_LAUNCH_TEXT, MAX_LAUNCH_VARIABLES,
    MAX_OPEN_PROJECTS, MAX_RECENT_PROJECTS, MAX_SCROLLED_FILES, MAX_SYNCED_DOCUMENT,
    MAX_TERMINAL_HEIGHT, MAX_TOOL_DIRECTORIES, MIN_TERMINAL_HEIGHT, MessageTimes, MissionLayout,
    OpenPanels, OpenProject, Page, PinPrompt, Region, RegionId, ReviewPane, ReviewTab,
    SCHEMA_VERSION, ScrolledFile, SendKey, SendScroll, SettingsSection, SidebarView,
    SplitDirection, Squeeze, SupervisorLayout, TERMINAL_HEIGHT, TerminalDock, TerminalState, Theme,
    Updates, ViewerMode, WidthLimits, WindowPlace, WorkbenchLayout, WorkspaceSettings,
    name_problem,
};
pub use store::{SettingsStore, StagedSave};
pub use texts::values::value_text;

#[derive(Debug, thiserror::Error)]
pub enum SettingsError {
    #[error("Workspace settings IO failed: {0}")]
    Io(#[from] std::io::Error),
    #[error("Workspace settings are not valid JSON: {0}")]
    Json(#[from] serde_json::Error),
    #[error("Workspace settings schema {0} is unsupported; the original file was preserved")]
    UnsupportedSchema(u32),
    /// The value is named in English, for the log; [`value_text`] is what a notice calls it.
    #[error("Workspace settings contain an invalid value: {0}")]
    Invalid(&'static str),
    #[error("No user configuration directory is available")]
    NoConfigDirectory,
}

impl SettingsError {
    /// The file is a newer Orin's, which only an update can read.
    pub fn from_newer(&self) -> bool {
        matches!(self, Self::UnsupportedSchema(schema) if *schema > SCHEMA_VERSION)
    }
}

#[cfg(test)]
mod tests {
    use super::{SCHEMA_VERSION, SettingsError};

    #[test]
    fn unit_only_a_later_schema_is_a_newer_orins() {
        assert!(SettingsError::UnsupportedSchema(SCHEMA_VERSION + 1).from_newer());
        assert!(!SettingsError::UnsupportedSchema(0).from_newer());
        assert!(!SettingsError::Invalid("text size").from_newer());
    }
}
