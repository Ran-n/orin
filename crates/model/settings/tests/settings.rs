// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/11 15:12:37.389561
//+ Revised: 	2026/11/25 19:50:55.360742
// -----------------------------------------------------------------------------

//! The settings model and its file, through the public API: choices, layouts, migration, validation
//! and saving. Nothing here draws a window.

use std::fs;

use orin_settings::{
    AGENT_IDS, AgentsPlacement, Appearance, Arrangement, FindSettings, Keymap, LayoutKind,
    MAX_AGENT_OPTION_TEXT, MAX_AGENT_OPTIONS, MAX_AGENTS, MAX_RECENT_PROJECTS, MIN_TERMINAL_HEIGHT,
    OpenPanels, Page, RegionId, ReviewTab, ScrolledFile, SettingsError, SettingsSection,
    SettingsStore, SidebarView, SplitDirection, SupervisorLayout, TerminalDock, Theme, Updates,
    ViewerMode, WorkbenchLayout, WorkspaceSettings,
};
use std::path::PathBuf;
use tempfile::TempDir;

#[path = "settings/arrangements.rs"]
mod arrangements;
#[path = "settings/byte_order_mark.rs"]
mod byte_order_mark;
#[path = "settings/choices.rs"]
mod choices;
#[path = "settings/documents.rs"]
mod documents;
#[path = "settings/editor_groups.rs"]
mod editor_groups;
#[path = "settings/keymap.rs"]
mod keymap;
#[path = "settings/layouts.rs"]
mod layouts;
#[path = "settings/lenient.rs"]
mod lenient;
#[path = "settings/migration.rs"]
mod migration;
#[path = "settings/mission.rs"]
mod mission;
#[path = "settings/savable.rs"]
mod savable;
#[path = "settings/scrolled.rs"]
mod scrolled;
#[path = "settings/store.rs"]
mod store;
#[path = "settings/store_limits.rs"]
mod store_limits;
#[path = "settings/store_order.rs"]
mod store_order;
#[path = "settings/validation.rs"]
mod validation;

fn fixed_settings() -> WorkspaceSettings {
    let mut settings = WorkspaceSettings {
        selected_file: Some(PathBuf::from("src/main.rs")),
        viewer_mode: ViewerMode::Staged,
        markdown_preview: true,
        selected_provider: "gemini".into(),
        active_session: 2,
        width: 1440.0,
        height: 900.0,
        position: Some((50.0, -12.0)),
        position_scale: Some(1.25),
        maximized: true,
        ..WorkspaceSettings::default()
    };
    set_places(&mut settings);
    settings.layout.supervisor = fixed_supervisor();
    settings.layout.terminal_open = true;
    settings.layout.terminal_height = 300.0;
    settings.appearance = Appearance {
        theme: Theme::GruvboxLight,
        text_size: 15.0,
        interface_font: Some("Inter".into()),
        code_font: Some("JetBrains Mono".into()),
    };
    settings.page = Some(Page::Settings(SettingsSection::Accounts));
    settings.updates = Updates {
        check_automatically: false,
        last_check: Some(1_795_000_000),
        skipped_version: Some("0.3.0".into()),
    };
    settings.find = FindSettings {
        query: "fn main".into(),
        case: true,
    };
    settings.keymap = fixed_keymap();
    settings
        .agent_options
        .entry("claude".into())
        .or_default()
        .insert("model".into(), "opus".into());
    settings
}

/// Where the files and the tree were left.
fn set_places(settings: &mut WorkspaceSettings) {
    settings.editor_cursor = 17;
    settings.expanded_folders = vec![PathBuf::from("src"), PathBuf::from("docs")];
    settings.scroll_lines = vec![ScrolledFile {
        path: PathBuf::from("src/main.rs"),
        line: 120,
    }];
    settings.tree_row = 4;
}

/// Supervisor with every saved width and choice changed from its default.
fn fixed_supervisor() -> SupervisorLayout {
    let mut supervisor = SupervisorLayout::default();
    supervisor.agents.width = 260.0;
    supervisor.pane.review.width = 420.0;
    supervisor.pane.review_tab = ReviewTab::Changes;
    supervisor.pane.documents.width = 520.0;
    supervisor.pane.documents.visible = false;
    supervisor.terminal_dock = TerminalDock::Column;
    supervisor.move_region(RegionId::Terminal, 1);
    supervisor
}

/// One shortcut rebound and one removed.
fn fixed_keymap() -> Keymap {
    let mut keymap = Keymap::default();
    keymap
        .overrides
        .insert("show_all_agents".into(), vec!["ctrl-alt-a".into()]);
    keymap
        .overrides
        .insert("toggle_terminal".into(), Vec::new());
    keymap
}

fn golden(text: &str) -> String {
    text.trim_start_matches('\u{feff}').replace("\r\n", "\n")
}

fn absolute(name: &str) -> PathBuf {
    std::env::temp_dir().join(name)
}
