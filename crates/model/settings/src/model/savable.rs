// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/23 16:51:03.384211
//+ Revised: 	2026/11/24 11:25:44.831335
// -----------------------------------------------------------------------------

//! Leaving out of a save what the settings file cannot hold: text past its limit, paths that are
//! not Unicode or too long, and expanded folders and scrolled files past their count. Without this, one long find
//! query or one oddly named folder would stop every other setting from being saved. Values Orin
//! itself got wrong are still refused, by validation, which applies the same path rule.

use super::{
    MAX_FIND_QUERY,
    scrolled::limit_scrolled,
    workspace::{MAX_AGENT_OPTION_TEXT, MAX_AGENT_OPTIONS, WorkspaceSettings, limit_expanded},
};
use std::{collections::BTreeMap, path::Path};

/// The longest path the file keeps, in bytes of its text.
pub(super) const MAX_PATH_TEXT: usize = 4_096;

impl WorkspaceSettings {
    /// These settings without what the file cannot hold; what is left out is logged.
    pub fn savable(&self) -> Self {
        let mut settings = self.clone();
        clamp_text(&mut settings.find.query, "find query");
        clamp_text(&mut settings.keyboard_search, "keyboard search");
        for (provider, options) in &mut settings.agent_options {
            clamp_options(provider, options);
        }
        settings.limit_paths();
        settings
    }

    /// Leaves out the paths the file cannot hold, and closes the oldest expanded folders past their
    /// limit. Used on save, and on load, so a file written before these limits still opens.
    pub(super) fn limit_paths(&mut self) {
        let groups = &mut self.layout.workbench.groups;
        let [first_tabs, second_tabs] = &mut groups.tabs;
        let single = [
            &mut self.project,
            &mut self.selected_file,
            &mut groups.second.selected_file,
        ];
        for path in single {
            if path.as_ref().is_some_and(|path| !keeps_path(path)) {
                *path = None;
            }
        }
        let lists = [
            &mut self.recent_projects,
            &mut self.tool_directories,
            &mut self.expanded_folders,
            first_tabs,
            second_tabs,
        ];
        for paths in lists {
            paths.retain(|path| keeps_path(path));
        }
        limit_expanded(&mut self.expanded_folders);
        self.scroll_lines.retain(|file| keeps_path(&file.path));
        limit_scrolled(&mut self.scroll_lines);
    }
}

/// `text` cut to the longest the file keeps, between characters.
fn clamp_text(text: &mut String, what: &str) {
    if let Some((end, _)) = text.char_indices().nth(MAX_FIND_QUERY) {
        tracing::warn!(target: "orin::settings", what, "too long to remember whole; its start is kept");
        text.truncate(end);
    }
}

/// `options` without those the file cannot hold, and no more than it keeps for one agent.
fn clamp_options(provider: &str, options: &mut BTreeMap<String, String>) {
    let before = options.len();
    let mut room = MAX_AGENT_OPTIONS;
    options.retain(|id, value| {
        let keep = room > 0 && is_option_text(id) && is_option_text(value);
        room -= usize::from(keep);
        keep
    });
    let dropped = before - options.len();
    if dropped > 0 {
        tracing::warn!(target: "orin::settings", provider, dropped, "agent options not remembered");
    }
}

/// Whether the file can hold `text` as an agent option's id or value.
pub(super) fn is_option_text(text: &str) -> bool {
    !text.is_empty() && text.len() <= MAX_AGENT_OPTION_TEXT
}

/// The one rule for a remembered path: JSON text is Unicode, and a path past `MAX_PATH_TEXT`
/// bytes has no place in the file. Validation and saving both apply it.
pub(super) fn path_fits(path: &Path) -> bool {
    path.to_str().is_some() && path.as_os_str().len() <= MAX_PATH_TEXT
}

/// [`path_fits`], logging a path that is left out.
fn keeps_path(path: &Path) -> bool {
    let fits = path_fits(path);
    if !fits {
        tracing::warn!(target: "orin::settings", "a remembered path is not Unicode or too long; not remembered");
    }
    fits
}
