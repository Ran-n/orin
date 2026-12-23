/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 17:25:39.082480
+ Revised: 	2026/12/23 17:25:39.082480
*/

//! The projects open at once, in the order they were opened, and what is remembered of each
//! project's folder while another one is shown: its files and tabs, the folders open in its tree,
//! and where they were scrolled. What belongs to the project shown lives in the settings' own
//! fields; its entry here holds its place in the list.
//!
//! Doesn't own: which project is shown (`WorkspaceSettings::project`) or the recent projects.

use super::{
    document::DocumentState, newest::NewestLimit, savable::path_fits, scrolled::ScrolledFile,
    validate::is_relative, workbench::EditorGroups, workspace::WorkspaceSettings,
};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// The most projects open at once.
pub const MAX_OPEN_PROJECTS: usize = 24;
/// What is kept of a project not shown, so that all of them together stay well inside the settings
/// file's size limit.
const FOLDERS: NewestLimit = NewestLimit {
    count: 200,
    bytes: 12 * 1_024,
};
const SCROLLED: NewestLimit = NewestLimit {
    count: 50,
    bytes: 4 * 1_024,
};

/// What is remembered of a project's folder while another project is shown.
#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct FolderState {
    /// The first editor group's file; the second's is in `groups`.
    pub document: DocumentState,
    pub groups: EditorGroups,
    pub expanded_folders: Vec<PathBuf>,
    pub scroll_lines: Vec<ScrolledFile>,
    pub tree_row: usize,
}

/// A project in the list of open ones.
#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct OpenProject {
    pub path: PathBuf,
    /// What its folder showed; the default for the project shown now.
    pub folder: FolderState,
}

impl FolderState {
    /// Every file and folder it names.
    fn paths(&self) -> impl Iterator<Item = &PathBuf> {
        let second = self.groups.second.selected_file.iter();
        self.document
            .selected_file
            .iter()
            .chain(second)
            .chain(self.groups.tabs.iter().flatten())
            .chain(&self.expanded_folders)
            .chain(self.scroll_lines.iter().map(|file| &file.path))
    }

    /// Whether every path is inside the folder and fits the file.
    fn is_valid(&self) -> bool {
        let named = self.document.selected_file.as_ref();
        self.paths()
            .all(|path| is_relative(path) && path_fits(path))
            && named.is_none_or(|file| file.file_name().is_some())
    }

    fn limit(&mut self) {
        FOLDERS.apply(&mut self.expanded_folders, |path| path.as_os_str().len());
        SCROLLED.apply(&mut self.scroll_lines, |file| file.path.as_os_str().len());
    }
}

impl OpenProject {
    pub(super) fn is_valid(&self) -> bool {
        self.path.is_absolute() && path_fits(&self.path) && self.folder.is_valid()
    }
}

/// Leaves out what the file can't hold: projects that can't be named, those past the limit, and
/// what a folder remembers when any of it can't be kept.
pub(super) fn limit_open_projects(projects: &mut Vec<OpenProject>) {
    let before = projects.len();
    projects.retain(|project| project.path.is_absolute() && path_fits(&project.path));
    projects.truncate(MAX_OPEN_PROJECTS);
    if projects.len() < before {
        tracing::warn!(target: "orin::settings", left_out = before - projects.len(), "open projects not remembered");
    }
    for project in projects {
        project.folder.limit();
        if !project.folder.is_valid() {
            tracing::warn!(target: "orin::settings", "an open project's files are not remembered");
            project.folder = FolderState::default();
        }
    }
}

impl WorkspaceSettings {
    fn open_project_mut(&mut self, path: &Path) -> Option<&mut OpenProject> {
        self.open_projects
            .iter_mut()
            .find(|project| project.path == path)
    }

    /// Whether `path` is one of the open projects.
    pub fn is_project_open(&self, path: &Path) -> bool {
        self.open_projects.iter().any(|open| open.path == path)
    }

    /// Whether another project can be opened beside those open.
    pub fn has_room_for_project(&self) -> bool {
        self.open_projects.len() < MAX_OPEN_PROJECTS
    }

    /// `shown` gives way to `next`: what its folder shows is kept in the list when it is still
    /// open, and what `next` showed last takes its place; `next` joins the list if it is new.
    pub fn change_project(&mut self, shown: Option<&Path>, next: &Path) {
        let left = self.take_folder();
        if let Some(project) = shown.and_then(|shown| self.open_project_mut(shown)) {
            project.folder = left;
        }
        self.keep_project_open(next);
        if let Some(project) = self.open_project_mut(next) {
            let folder = std::mem::take(&mut project.folder);
            self.show_folder(folder);
        }
    }

    /// `path` joins the open projects, as the last of them, unless it is there.
    pub fn keep_project_open(&mut self, path: &Path) {
        if !self.is_project_open(path) {
            self.open_projects.push(OpenProject {
                path: path.to_owned(),
                folder: FolderState::default(),
            });
        }
    }

    /// `path` leaves the open projects; the one to show in its place, the next or else the one
    /// before.
    pub fn close_open_project(&mut self, path: &Path) -> Option<PathBuf> {
        let place = self
            .open_projects
            .iter()
            .position(|project| project.path == path)?;
        self.open_projects.remove(place);
        let neighbour = self
            .open_projects
            .get(place)
            .or_else(|| self.open_projects.last())?;
        Some(neighbour.path.clone())
    }

    /// Take out what the folder shown shows, leaving the state of a folder never opened.
    fn take_folder(&mut self) -> FolderState {
        let folder = FolderState {
            document: DocumentState {
                selected_file: self.selected_file.clone(),
                viewer_mode: self.viewer_mode,
                editor_cursor: self.editor_cursor,
            },
            groups: self.layout.workbench.groups.clone(),
            expanded_folders: self.expanded_folders.clone(),
            scroll_lines: self.scroll_lines.clone(),
            tree_row: self.tree_row,
        };
        self.forget_folder();
        folder
    }

    fn show_folder(&mut self, folder: FolderState) {
        self.selected_file = folder.document.selected_file;
        self.viewer_mode = folder.document.viewer_mode;
        self.editor_cursor = folder.document.editor_cursor;
        self.layout.workbench.groups = folder.groups;
        self.expanded_folders = folder.expanded_folders;
        self.scroll_lines = folder.scroll_lines;
        self.tree_row = folder.tree_row;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An absolute path on every system.
    fn project(name: &str) -> PathBuf {
        std::env::temp_dir().join(name)
    }

    fn showing(file: &str) -> WorkspaceSettings {
        let mut settings = WorkspaceSettings {
            selected_file: Some(file.into()),
            expanded_folders: vec!["src".into()],
            tree_row: 7,
            ..WorkspaceSettings::default()
        };
        settings.layout.workbench.groups.tabs[0].push(file.into());
        settings.remember_scroll(Path::new(file), 40);
        settings
    }

    #[test]
    fn unit_each_project_gets_its_own_files_and_folders_back() {
        let (one, two) = (project("one"), project("two"));
        let mut settings = showing("one.rs");
        settings.keep_project_open(&one);
        settings.change_project(Some(&one), &two);
        assert_eq!(settings.selected_file, None, "a new project starts empty");
        assert!(settings.expanded_folders.is_empty());
        assert_eq!(settings.tree_row, 0);
        settings.selected_file = Some("two.rs".into());
        settings.change_project(Some(&two), &one);
        let back = showing("one.rs");
        assert_eq!(settings.selected_file, back.selected_file);
        assert_eq!(settings.expanded_folders, back.expanded_folders);
        assert_eq!(settings.scroll_lines, back.scroll_lines);
        assert_eq!(settings.tree_row, 7);
        assert_eq!(
            settings.layout.workbench.groups,
            back.layout.workbench.groups
        );
        settings.change_project(Some(&one), &two);
        assert_eq!(settings.selected_file, Some("two.rs".into()));
        assert_eq!(settings.open_projects.len(), 2, "neither is listed twice");
    }

    #[test]
    fn unit_a_project_left_for_good_keeps_nothing() {
        let mut settings = showing("gone.rs");
        settings.change_project(Some(&project("gone")), &project("next"));
        assert_eq!(settings.selected_file, None);
        assert_eq!(settings.open_projects.len(), 1);
    }

    #[test]
    fn unit_closing_a_project_goes_to_the_next_then_the_one_before() {
        let mut settings = WorkspaceSettings::default();
        for name in ["a", "b", "c"] {
            settings.keep_project_open(&project(name));
        }
        assert_eq!(
            settings.close_open_project(&project("b")),
            Some(project("c"))
        );
        assert_eq!(
            settings.close_open_project(&project("c")),
            Some(project("a"))
        );
        assert_eq!(settings.close_open_project(&project("a")), None);
        assert_eq!(settings.close_open_project(&project("a")), None, "not open");
    }

    #[test]
    fn unit_open_projects_survive_a_save_and_what_cannot_be_kept_is_left_out() {
        let mut settings = showing("one.rs");
        let (one, two) = (project("one"), project("two"));
        settings.keep_project_open(&one);
        settings.change_project(Some(&one), &two);
        settings.open_projects.push(OpenProject {
            path: "relative".into(),
            ..OpenProject::default()
        });
        let mut outside = OpenProject {
            path: project("three"),
            ..OpenProject::default()
        };
        outside.folder.expanded_folders.push("../elsewhere".into());
        settings.open_projects.push(outside);
        assert!(settings.validate().is_err(), "never written as it is");
        let saved = settings.savable();
        saved.validate().unwrap();
        let read = WorkspaceSettings::from_json(serde_json::to_value(&saved).unwrap()).unwrap();
        assert_eq!(read.open_projects, saved.open_projects);
        let paths: Vec<&PathBuf> = read.open_projects.iter().map(|open| &open.path).collect();
        assert_eq!(paths, [&one, &two, &project("three")]);
        assert_eq!(
            read.open_projects[0].folder,
            settings.open_projects[0].folder
        );
        assert_eq!(read.open_projects[2].folder, FolderState::default());
    }

    #[test]
    fn unit_every_project_full_still_fits_the_settings_file() {
        let mut settings = WorkspaceSettings::default();
        for index in 0..MAX_OPEN_PROJECTS + 3 {
            settings.keep_project_open(&project(&format!("project-{index}")));
        }
        for open in &mut settings.open_projects {
            let folder = &mut open.folder;
            folder.expanded_folders = (0..5_000).map(|n| format!("folder-{n}").into()).collect();
            folder.scroll_lines = (0..5_000)
                .map(|line| ScrolledFile {
                    path: format!("file-{line}").into(),
                    line,
                })
                .collect();
        }
        let saved = settings.savable();
        assert_eq!(saved.open_projects.len(), MAX_OPEN_PROJECTS);
        let newest = saved.open_projects[0].folder.expanded_folders.last();
        assert_eq!(newest, Some(&PathBuf::from("folder-4999")));
        let size = serde_json::to_string_pretty(&saved).unwrap().len();
        assert!(size < 700 * 1_024, "{size} bytes of the 1 MiB");
    }
}
