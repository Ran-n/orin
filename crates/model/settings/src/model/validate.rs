/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/16 12:25:48.257037
+ Revised: 	2026/12/23 17:25:49.354568
*/

//! Checks that settings read from disk are ones Orin could have written.

use super::{
    Appearance, MAX_FIND_QUERY, SCHEMA_VERSION,
    agents::is_known,
    open_projects::{MAX_OPEN_PROJECTS, OpenProject},
    savable::{is_option_text, path_fits},
    updates::MAX_VERSION_TEXT,
    workspace::{
        MAX_AGENT_OPTIONS, MAX_AGENTS, MAX_EXPANDED_FOLDERS, MAX_RECENT_PROJECTS, WorkspaceSettings,
    },
};
use crate::SettingsError;
use std::path::{Component, Path};

/// The most folders searched for agent tools that can be saved.
pub const MAX_TOOL_DIRECTORIES: usize = 32;

/// Return [`SettingsError::Invalid`] naming `what` from the enclosing check unless `valid` holds.
macro_rules! ensure {
    ($valid:expr, $what:expr $(,)?) => {
        if !$valid {
            return Err(SettingsError::Invalid($what));
        }
    };
}

impl WorkspaceSettings {
    pub fn validate(&self) -> Result<(), SettingsError> {
        if self.schema_version != SCHEMA_VERSION {
            return Err(SettingsError::UnsupportedSchema(self.schema_version));
        }
        self.validate_window()?;
        self.validate_layout()?;
        self.validate_appearance()?;
        self.validate_paths()?;
        self.validate_recent()?;
        self.validate_open_projects()?;
        self.validate_agent_options()?;
        self.validate_updates()?;
        self.validate_tools()?;
        self.validate_launch()?;
        self.validate_editing()?;
        ensure!(is_known(&self.selected_provider), "selected_provider");
        Ok(())
    }

    /// Find queries, keyboard shortcuts, the account's username and the editor cursor.
    fn validate_editing(&self) -> Result<(), SettingsError> {
        ensure!(
            self.find.query.chars().count() <= MAX_FIND_QUERY,
            "find query",
        );
        ensure!(self.keymap.is_valid(), "keyboard shortcuts");
        ensure!(self.account.is_valid(), "account");
        ensure!(
            self.keyboard_search.chars().count() <= MAX_FIND_QUERY,
            "keyboard search",
        );
        let cursor_fits = self.editor_cursor <= orin_project::MAX_FILE_BYTES;
        ensure!(cursor_fits, "editor cursor");
        Ok(())
    }

    /// Each agent's launch: as many agents as options are kept for, each with what Orin could
    /// have written. A name that isn't a variable's is kept as typed, and left out at the start.
    fn validate_launch(&self) -> Result<(), SettingsError> {
        let valid = self.agent_launch.len() <= MAX_AGENTS
            && self
                .agent_launch
                .iter()
                .all(|(agent, launch)| is_option_text(agent) && launch.is_valid());
        ensure!(valid, "agent launch");
        Ok(())
    }

    fn validate_tools(&self) -> Result<(), SettingsError> {
        let folders = &self.tool_directories;
        let valid = folders.len() <= MAX_TOOL_DIRECTORIES
            && folders
                .iter()
                .all(|path| path.is_absolute() && path_fits(path));
        ensure!(valid, "agent tool folders");
        Ok(())
    }

    fn validate_window(&self) -> Result<(), SettingsError> {
        let sized = [self.width, self.height]
            .iter()
            .all(|length| length.is_finite() && *length > 0.0);
        ensure!(sized, "window size");
        let placed = self
            .position
            .is_none_or(|(x, y)| x.is_finite() && y.is_finite());
        ensure!(placed, "window position");
        let scaled = self
            .position_scale
            .is_none_or(|scale| scale.is_finite() && scale > 0.0);
        ensure!(scaled, "window position scale");
        let chat = self.chat_window.is_none_or(|place| place.is_valid());
        ensure!(chat, "chat window");
        Ok(())
    }

    /// Only sizes Orin could have written are saved; loading clamps a damaged file first.
    fn validate_layout(&self) -> Result<(), SettingsError> {
        ensure!(self.layout.is_valid(), "layout");
        Ok(())
    }

    fn validate_appearance(&self) -> Result<(), SettingsError> {
        let size = self.appearance.text_size;
        let sizes = Appearance::MIN_TEXT_SIZE..=Appearance::MAX_TEXT_SIZE;
        ensure!(size.is_finite() && sizes.contains(&size), "text size");
        let fonts = [&self.appearance.interface_font, &self.appearance.code_font];
        let valid = fonts.into_iter().flatten().all(|name| {
            !name.trim().is_empty()
                && name.len() <= Appearance::MAX_FONT_NAME
                && !name.chars().any(char::is_control)
        });
        ensure!(valid, "font name");
        Ok(())
    }

    fn validate_open_projects(&self) -> Result<(), SettingsError> {
        let open = &self.open_projects;
        let valid = open.len() <= MAX_OPEN_PROJECTS && open.iter().all(OpenProject::is_valid);
        ensure!(valid, "open projects");
        Ok(())
    }

    fn validate_recent(&self) -> Result<(), SettingsError> {
        let recent = &self.recent_projects;
        let valid = recent.len() <= MAX_RECENT_PROJECTS
            && recent
                .iter()
                .all(|path| path.is_absolute() && path_fits(path));
        ensure!(valid, "recent projects");
        Ok(())
    }

    /// The agents may be a newer Orin's, so only how much is remembered is checked.
    fn validate_agent_options(&self) -> Result<(), SettingsError> {
        let fit = self.agent_options.iter().all(|(provider, options)| {
            is_option_text(provider)
                && options.len() <= MAX_AGENT_OPTIONS
                && options
                    .iter()
                    .all(|(id, value)| is_option_text(id) && is_option_text(value))
        });
        let valid = fit && self.agent_options.len() <= MAX_AGENTS;
        ensure!(valid, "agent options");
        Ok(())
    }

    fn validate_updates(&self) -> Result<(), SettingsError> {
        let skipped = self.updates.skipped_version.as_deref();
        let valid = skipped.is_none_or(|version| {
            version.len() <= MAX_VERSION_TEXT && semver::Version::parse(version).is_ok()
        });
        ensure!(valid, "skipped update version");
        Ok(())
    }

    fn validate_paths(&self) -> Result<(), SettingsError> {
        let paths = self
            .selected_file
            .iter()
            .chain(self.expanded_folders.iter())
            .chain(self.scroll_lines.iter().map(|file| &file.path));
        ensure!(
            paths
                .clone()
                .all(|path| is_relative(path) && path_fits(path)),
            "project-relative path"
        );
        let groups = &self.layout.workbench.groups;
        let remembered = self
            .project
            .iter()
            .chain(groups.second.selected_file.iter())
            .chain(groups.tabs.iter().flatten());
        ensure!(
            remembered.clone().all(|path| path_fits(path)),
            "remembered path"
        );
        ensure!(
            self.expanded_folders.len() <= MAX_EXPANDED_FOLDERS,
            "expanded folders"
        );
        // An empty or `.` file path names the project folder itself, which can't be opened.
        let names_a_file = self.selected_file.as_ref().is_none_or(|file| {
            file.components()
                .any(|part| matches!(part, Component::Normal(_)))
        });
        ensure!(names_a_file, "selected file path");
        Ok(())
    }
}

pub(super) fn is_relative(path: &Path) -> bool {
    path.components()
        .all(|part| matches!(part, Component::Normal(_) | Component::CurDir))
}
