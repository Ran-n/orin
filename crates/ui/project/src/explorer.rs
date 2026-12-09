// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/11 17:28:14.881191
//+ Revised: 	2026/11/26 06:01:29.072709
// -----------------------------------------------------------------------------

//! The Files view: lazy folder navigation over the [`ProjectModel`] it observes. Choosing a
//! folder opens or closes it in the model; choosing a file asks the window to open it
//! ([`ExplorerEvent::Open`]), which picks the editor group.

mod keyboard;
#[cfg(all(test, feature = "test-support"))]
mod menu_tests;
mod place;
mod row;
#[cfg(all(test, feature = "test-support"))]
mod tests;
mod tree_list;

use super::{
    controls::Controls,
    project_model::{FolderState, ProjectModel},
    shared::{Shared, SharedAccess},
    theme,
};
use gpui::{App, Context, Entity, EventEmitter, FocusHandle, Window, prelude::*};
use orin_project::Entry;
use place::Restoring;
use std::path::{Path, PathBuf};
use tree_list::{TreeList, TreeRow};

const MAX_ENTRIES: usize = 1000;
const MAX_DEPTH: usize = 24;
const TOO_DEEP: &str =
    "Folders this deep aren't shown here. Open a parent folder as the project to see them.";
const MORE_ENTRIES: &str = "Showing the first 1,000 entries in this folder.";
const EMPTY_FOLDER: &str = "This folder is empty.";
const LOADING: &str = "Loading…";
/// Its read couldn't start (which the error banner says).
const NOT_READ: &str = "Not read yet.";

/// What the Files view asks of the window.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ExplorerEvent {
    /// Open the project file at this path in the active editor.
    Open(PathBuf),
    /// Open the right-click menu of the row for this path, hanging from the control `anchor`.
    Menu { path: PathBuf, anchor: String },
}

pub struct Explorer {
    shared: Entity<Shared>,
    controls: Controls,
    project: Entity<ProjectModel>,
    focus: FocusHandle,
    list: TreeList,
    /// The entry the arrow keys are on, marked while the tree has the keyboard.
    cursor: Option<PathBuf>,
    /// The arrow keys moved: the next drawing scrolls their row into view.
    reveal_cursor: bool,
    restoring: Restoring,
    /// The project generation the rows and their place belong to.
    folder: u64,
}

impl EventEmitter<ExplorerEvent> for Explorer {}

impl SharedAccess for Explorer {
    fn shared(&self) -> &Entity<Shared> {
        &self.shared
    }
}

impl Explorer {
    pub fn new(
        shared: Entity<Shared>,
        controls: Controls,
        project: Entity<ProjectModel>,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.observe(&project, |_, _, cx| cx.notify()).detach();
        cx.observe(&shared, |_, _, cx| cx.notify()).detach();
        Self {
            shared,
            controls,
            project,
            focus: cx.focus_handle().tab_stop(true),
            list: TreeList::default(),
            cursor: None,
            reveal_cursor: false,
            restoring: Restoring::default(),
            folder: 0,
        }
    }

    /// A folder opens or closes; a file is asked to open.
    pub fn open_entry(&mut self, entry: &Entry, cx: &mut Context<Self>) {
        let path = entry.relative_path.clone();
        if entry.is_dir {
            self.project
                .update(cx, |project, cx| project.toggle_folder(path, cx));
        } else {
            cx.emit(ExplorerEvent::Open(path));
        }
    }

    /// Whether the folder at `path` is open in the tree.
    fn is_expanded(&self, path: &PathBuf, cx: &App) -> bool {
        self.settings(cx).expanded_folders.contains(path)
    }

    /// Every row of the tree, top to bottom.
    fn rows<'a>(&self, cx: &'a App) -> Vec<TreeRow<&'a Entry>> {
        let mut rows = Vec::new();
        if self.project.read(cx).project.is_some() {
            self.add_folder(Path::new(""), 0, (&mut rows, cx));
        }
        rows
    }

    /// The rows of `parent`'s entries, each open folder followed by its own.
    fn add_folder<'a>(
        &self,
        parent: &Path,
        depth: usize,
        (rows, cx): (&mut Vec<TreeRow<&'a Entry>>, &'a App),
    ) {
        let model = self.project.read(cx);
        let entries = match model.folder_state(parent) {
            FolderState::Read => model.entries.get(parent).map_or(&[][..], Vec::as_slice),
            FolderState::Reading => return rows.push(TreeRow::EntryNote(LOADING, depth)),
            FolderState::Failed(reason) => return rows.push(TreeRow::Note(reason)),
            FolderState::Unread => return rows.push(TreeRow::EntryNote(NOT_READ, depth)),
        };
        if entries.is_empty() {
            return rows.push(TreeRow::EntryNote(EMPTY_FOLDER, depth));
        }
        for entry in entries.iter().take(MAX_ENTRIES) {
            self.add_entry(entry, depth, (&mut *rows, cx));
        }
        if entries.len() > MAX_ENTRIES {
            rows.push(TreeRow::Note(MORE_ENTRIES));
        }
    }

    /// An entry's row, then, when it is an open folder, the rows inside it.
    fn add_entry<'a>(
        &self,
        entry: &'a Entry,
        depth: usize,
        (rows, cx): (&mut Vec<TreeRow<&'a Entry>>, &'a App),
    ) {
        rows.push(TreeRow::Entry(entry, depth));
        if !(entry.is_dir && self.is_expanded(&entry.relative_path, cx)) {
            return;
        }
        if depth < MAX_DEPTH {
            self.add_folder(&entry.relative_path, depth + 1, (rows, cx));
        } else {
            // An open folder that shows nothing would look empty; say why instead.
            rows.push(TreeRow::Note(TOO_DEEP));
        }
    }

    /// Give the list the tree as it is now; the row the arrow keys are on, marked while the tree
    /// has the keyboard.
    fn follow(&mut self, window: &Window, cx: &App) -> Option<usize> {
        self.forget_closed_folder(cx);
        let rows = self.rows(cx);
        let cursor = self.cursor_row(&rows, cx);
        self.list.follow(&rows);
        self.restore_place(&rows, cx);
        if std::mem::take(&mut self.reveal_cursor)
            && let Some(index) = cursor
        {
            self.list.reveal(index);
        }
        cursor.filter(|_| self.focus.is_focused(window))
    }

    /// Another folder opened: its tree starts from where it was last shown, not from where the
    /// one before was scrolled.
    fn forget_closed_folder(&mut self, cx: &App) {
        let folder = self.project.read(cx).generation;
        if folder != self.folder {
            self.folder = folder;
            self.list = TreeList::default();
            self.cursor = None;
            self.restoring = Restoring::Awaited;
        }
    }
}

impl Render for Explorer {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let marked = self.follow(window, cx);
        self.remember_place(cx);
        let draw = cx.processor(move |view, index, _, cx| {
            view.draw_row(index, (marked == Some(index)).into(), cx)
        });
        theme::column()
            .id("project-tree")
            .flex_1()
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::key_down))
            .on_action(cx.listener(Self::reveal_by_tab))
            .child(self.list.element(draw))
    }
}
