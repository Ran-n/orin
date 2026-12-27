/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/16 12:25:48.387607
+ Revised: 	2026/12/27 03:20:05.290662
*/

//! Everything Orin remembers about the workspace between runs.

use super::{
    AccountSettings, AgentChat, Appearance, FindSettings, Keymap, Layout, Page, SCHEMA_VERSION,
    SettingsSection, Updates, ViewerMode, WindowPlace,
    agent_launch::AgentLaunch,
    agents::DEFAULT_AGENT,
    migrate::{migrate_v1, migrate_v2},
    newest::NewestLimit,
    open_projects::OpenProject,
    scrolled::ScrolledFile,
};
use crate::SettingsError;
use orin_i18n::Language;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};

/// Most recent projects remembered for the Welcome page.
pub const MAX_RECENT_PROJECTS: usize = 10;
/// Most folders kept open in the project tree. Past it the folder opened longest ago is closed, so
/// the file stays well inside its size limit.
pub const MAX_EXPANDED_FOLDERS: usize = 1_000;
/// The most bytes their paths take together, so they can never fill the settings file, which holds
/// 1 MiB.
const MAX_EXPANDED_BYTES: usize = 256 * 1_024;
/// Limits on remembered agent choices, so a damaged file can't grow without bound.
pub const MAX_AGENT_OPTIONS: usize = 16;
/// The most agents options are remembered for; a newer Orin may know more than this one.
pub const MAX_AGENTS: usize = 64;
pub const MAX_AGENT_OPTION_TEXT: usize = 200;
/// The window's size on first start.
const DEFAULT_WIDTH: f32 = 1440.0;
const DEFAULT_HEIGHT: f32 = 860.0;

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct WorkspaceSettings {
    pub schema_version: u32,
    pub project: Option<PathBuf>,
    pub selected_file: Option<PathBuf>,
    #[serde(deserialize_with = "super::lenient::known")]
    pub viewer_mode: ViewerMode,
    /// Show Markdown files rendered instead of as editable source.
    pub markdown_preview: bool,
    pub editor_cursor: usize,
    #[serde(deserialize_with = "super::agents::known_agent")]
    pub selected_provider: String,
    pub active_session: usize,
    /// Where the regions sit, how wide they are, and the terminal drawer (schema 3).
    pub layout: Layout,
    pub appearance: Appearance,
    /// The language chosen; left out of the file, and the system's used, until one is. Kept on this
    /// computer, whose system it may differ from.
    #[serde(
        deserialize_with = "super::lenient::known_or_none",
        skip_serializing_if = "Option::is_none"
    )]
    pub language: Option<Language>,
    /// The page shown in place of the regions, or `None` when the regions are shown.
    #[serde(deserialize_with = "super::lenient::known_page")]
    pub page: Option<Page>,
    /// Absolute paths of recently opened projects, most recent first.
    pub recent_projects: Vec<PathBuf>,
    /// The projects open at once, in the order they were opened, the one shown included; left out
    /// of the file while none is.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub open_projects: Vec<OpenProject>,
    /// Each agent's last chosen session options (model, effort, mode), by provider id and option id.
    /// A newer Orin's agents keep theirs.
    pub agent_options: BTreeMap<String, BTreeMap<String, String>>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub tool_directories: Vec<PathBuf>,
    pub width: f32,
    pub height: f32,
    pub position: Option<(f32, f32)>,
    /// The scale of the display `position` is on, since each display counts in its own; absent in
    /// older files.
    pub position_scale: Option<f32>,
    /// Open maximized; the size and place are those it returns to. Absent in older files.
    pub maximized: bool,
    /// Where the last chat window was; left out of the file until one has opened.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chat_window: Option<WindowPlace>,
    pub expanded_folders: Vec<PathBuf>,
    /// Where the folder's files were last scrolled, the newest last; absent in older files.
    pub scroll_lines: Vec<ScrolledFile>,
    /// The first row of the Files tree on screen, counted from 0; absent in older files.
    pub tree_row: usize,
    /// Added in schema 2 with defaults, so older files load unchanged.
    pub updates: Updates,
    /// The editor's last find query and case toggle; absent in older files.
    pub find: FindSettings,
    /// The keyboard shortcuts the user changed; absent in older files.
    pub keymap: Keymap,
    /// What Settings › Keyboard's search box holds; left out of the file while empty.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub keyboard_search: String,
    /// Who is signed in to the optional Orin account, for the first frame; absent in older files,
    /// and left out of the file while signed out with the sync on.
    #[serde(skip_serializing_if = "AccountSettings::is_empty")]
    pub account: AccountSettings,
    /// Settings › Agents; absent in older files, which load with its defaults.
    pub agent_chat: AgentChat,
    /// Settings › Agents › Launch, by agent id; left out of the file while empty, and kept on
    /// this computer (never synced), since a value may be a secret.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub agent_launch: BTreeMap<String, AgentLaunch>,
}

impl Default for WorkspaceSettings {
    // Named exception to the function-length rule: one flat table of every field's default.
    // Splitting it would scatter where each default is set, and the struct literal has no seam.
    fn default() -> Self {
        Self {
            schema_version: SCHEMA_VERSION,
            project: None,
            selected_file: None,
            viewer_mode: ViewerMode::File,
            markdown_preview: false,
            editor_cursor: 0,
            selected_provider: DEFAULT_AGENT.into(),
            active_session: 0,
            layout: Layout::default(),
            appearance: Appearance::default(),
            language: None,
            page: None,
            recent_projects: Vec::new(),
            open_projects: Vec::new(),
            agent_options: BTreeMap::new(),
            tool_directories: Vec::new(),
            width: DEFAULT_WIDTH,
            height: DEFAULT_HEIGHT,
            position: None,
            position_scale: None,
            maximized: false,
            chat_window: None,
            expanded_folders: Vec::new(),
            scroll_lines: Vec::new(),
            tree_row: 0,
            updates: Updates::default(),
            find: FindSettings::default(),
            keymap: Keymap::default(),
            keyboard_search: String::new(),
            account: AccountSettings::default(),
            agent_chat: AgentChat::default(),
            agent_launch: BTreeMap::new(),
        }
    }
}

/// Closes the oldest folders past [`MAX_EXPANDED_FOLDERS`] or [`MAX_EXPANDED_BYTES`], and logs how
/// many.
pub(super) fn limit_expanded(folders: &mut Vec<PathBuf>) {
    let limit = NewestLimit {
        count: MAX_EXPANDED_FOLDERS,
        bytes: MAX_EXPANDED_BYTES,
    };
    let excess = limit.apply(folders, |folder| folder.as_os_str().len());
    if excess > 0 {
        tracing::warn!(target: "orin::settings", excess, "too many open folders; the oldest are closed");
    }
}

impl WorkspaceSettings {
    /// Read any supported schema version, upgrading older files in memory.
    /// The file on disk is only rewritten by a later save, so a failed upgrade never loses data.
    pub fn from_json(value: Value) -> Result<Self, SettingsError> {
        let version = value
            .get("schema_version")
            .and_then(Value::as_u64)
            .map_or(Ok(SCHEMA_VERSION), u32::try_from)
            .map_err(|_| SettingsError::Invalid("schema version"))?;
        let value = match version {
            1 => migrate_v2(migrate_v1(value)?)?,
            2 => migrate_v2(value)?,
            SCHEMA_VERSION => value,
            other => return Err(SettingsError::UnsupportedSchema(other)),
        };
        let mut settings: Self = serde_json::from_value(value)?;
        settings.limit_paths();
        settings.layout.normalize();
        settings.validate()?;
        Ok(settings)
    }

    /// Open the folder at `path` in the project tree, as the newest; past [`MAX_EXPANDED_FOLDERS`]
    /// the folder opened longest ago is closed.
    pub fn expand_folder(&mut self, path: PathBuf) {
        self.expanded_folders.push(path);
        limit_expanded(&mut self.expanded_folders);
    }

    /// Put `path` first in the recent projects, without duplicates, keeping the newest few.
    pub fn remember_project(&mut self, path: &Path) {
        if !path.is_absolute() {
            return;
        }
        self.recent_projects.retain(|recent| recent != path);
        self.recent_projects.insert(0, path.to_owned());
        self.recent_projects.truncate(MAX_RECENT_PROJECTS);
    }

    /// The open Settings section, if the Settings page is shown.
    pub fn settings_section(&self) -> Option<SettingsSection> {
        match self.page {
            Some(Page::Settings(section)) => Some(section),
            _ => None,
        }
    }
}
