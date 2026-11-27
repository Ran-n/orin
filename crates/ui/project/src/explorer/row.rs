// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 12:25:42.294768
//+ Revised: 	2026/11/26 15:30:45.253601
// -----------------------------------------------------------------------------

//! One row of the project tree: a file or folder, with its Git change, or a note in their place.
//!
//! Doesn't own: which rows there are (`explorer.rs`).

use super::{Explorer, TreeRow};
use crate::{
    assets::Icon,
    controls::{Availability, icon, measured},
    cursor::cursor_ring,
    file_icons::{FolderKind, FolderState, file_icon, folder_icon, folder_kind_for},
    selection::Selection,
    shared::SharedAccess,
    theme,
    widgets::empty_hint,
};
use gpui::{
    AnyElement, App, Context, Div, MouseButton, MouseDownEvent, SharedString, Stateful, Window,
    div, prelude::*, rgb,
};
use orin_project::{Entry, FileStatus, GitStatus};

/// A row's padding before its indent, and how far each level is set in.
const ROW_PADDING: f32 = 8.0;
const INDENT: f32 = 12.0;
/// The mark on a folder that holds changes.
const FOLDER_CHANGE_MARK: &str = "•";

/// An entry where the tree shows it: how deep it is set in, and the Git state it is coloured by.
#[derive(Clone, Copy)]
struct TreeEntry<'a> {
    entry: &'a Entry,
    depth: usize,
    git: Option<&'a GitStatus>,
}

/// The path as the test driver names it: with forward slashes on every system.
fn path_id(entry: &Entry) -> String {
    entry.relative_path.to_string_lossy().replace('\\', "/")
}

/// A folder's chevron, or the room one takes so file names line up with folder names.
fn chevron(entry: &Entry, state: FolderState) -> AnyElement {
    if !entry.is_dir {
        return div()
            .w(theme::scaled(theme::ICON_SIZE))
            .flex_shrink_0()
            .into_any_element();
    }
    let glyph = match state {
        FolderState::Open => Icon::ChevronDown,
        FolderState::Closed => Icon::ChevronRight,
    };
    icon(glyph, theme::colors().faint).into_any_element()
}

/// The entry's icon: its folder icon, open or closed, or its file icon.
fn entry_icon(entry: &Entry, state: FolderState) -> AnyElement {
    let (glyph, color) = if entry.is_dir {
        folder_icon(&entry.name, state)
    } else {
        file_icon(&entry.name)
    };
    icon(glyph, color).into_any_element()
}

/// The entry's name, in the colour its Git state and selection give it.
fn name_cell(entry: &Entry, git: Option<&GitStatus>, selection: Selection) -> Div {
    theme::clipped(entry.name.clone()).text_color(rgb(name_color(entry, git, selection)))
}

/// A press on an entry's row: a folder opens or closes, and a file is asked to open. The rest of
/// a double click does nothing, or a folder would close and open again.
fn open_on_press(
    entry: &Entry,
    cx: &Context<Explorer>,
) -> impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static {
    let entry = entry.clone();
    cx.listener(move |view, event: &MouseDownEvent, window, cx| {
        // As with any control, a press of the mouse leaves the keyboard where it is.
        window.prevent_default();
        if event.click_count > 1 {
            return;
        }
        view.cursor = Some(entry.relative_path.clone());
        view.open_entry(&entry, cx)
    })
}

/// A note as tall as an entry, where a folder's entries would be.
fn entry_note(text: &'static str, depth: usize) -> AnyElement {
    theme::row()
        .h(theme::scaled(theme::ROW_HEIGHT))
        .pl(theme::scaled(ROW_PADDING + depth as f32 * INDENT))
        .pr_2()
        .flex_shrink_0()
        .text_size(theme::scaled(theme::SMALL_TEXT))
        .text_color(rgb(theme::colors().muted))
        .child(theme::clipped(text))
        .into_any_element()
}

fn row_box(id: &str, depth: usize, selection: Selection) -> Stateful<Div> {
    div()
        .id(SharedString::from(id.to_owned()))
        .relative()
        .h(theme::scaled(theme::ROW_HEIGHT))
        .pl(theme::scaled(ROW_PADDING + depth as f32 * INDENT))
        .pr_2()
        .flex()
        .items_center()
        .gap_1()
        .flex_shrink_0()
        .when(selection.is_selected(), |row| {
            row.bg(rgb(theme::colors().active))
        })
        .cursor_pointer()
        .hover(|style| style.bg(rgb(theme::colors().hover)))
}

impl Explorer {
    /// The row at `index` as drawn; `cursor` marks the one the arrow keys are on.
    pub(super) fn draw_row(
        &self,
        index: usize,
        cursor: Selection,
        cx: &Context<Self>,
    ) -> AnyElement {
        let git = self.project.read(cx).git.as_ref();
        match self.list.rows.get(index) {
            Some(TreeRow::Entry(entry, depth)) => {
                let depth = *depth;
                self.tree_row(TreeEntry { entry, depth, git }, cursor, cx)
            }
            Some(TreeRow::Note(text)) => empty_hint(text),
            Some(TreeRow::EntryNote(text, depth)) => entry_note(text, *depth),
            None => gpui::Empty.into_any_element(),
        }
    }

    fn tree_row(&self, at: TreeEntry, cursor: Selection, cx: &Context<Self>) -> AnyElement {
        let TreeEntry { entry, depth, git } = at;
        let kind = if entry.is_dir { "folder" } else { "file" };
        let id = format!("{kind}:{}", path_id(entry));
        let state = if self.is_expanded(&entry.relative_path, cx) {
            FolderState::Open
        } else {
            FolderState::Closed
        };
        let selected = self.settings(cx).selected_file.as_ref() == Some(&entry.relative_path);
        let selection = Selection::from(selected);
        row_box(&id, depth, selection)
            .child(chevron(entry, state))
            .child(entry_icon(entry, state))
            .child(name_cell(entry, git, selection))
            .children(self.change_mark(entry, git))
            .child(measured(id, !self.closing(cx), &self.controls))
            .when(cursor.is_selected(), |row| row.child(cursor_ring()))
            .on_mouse_down(MouseButton::Left, open_on_press(entry, cx))
            .into_any_element()
    }

    /// The change's letter after the name, or a dot on a folder that holds changes.
    fn change_mark(&self, entry: &Entry, git: Option<&GitStatus>) -> Option<Stateful<Div>> {
        let change = change(entry, git)?;
        let id = format!("git-{}", path_id(entry));
        let mark = if entry.is_dir {
            FOLDER_CHANGE_MARK
        } else {
            change.letter()
        };
        let element = div()
            .id(SharedString::from(id.clone()))
            .relative()
            .flex_shrink_0()
            .pl_1()
            .text_size(theme::scaled(theme::SMALL_TEXT))
            .text_color(rgb(theme::colors().git.color(change)))
            .child(mark)
            .child(measured(id, Availability::Enabled, &self.controls));
        Some(element)
    }
}

/// Like VS Code: Git changes colour the name and add a letter (a dot on folders).
fn change(entry: &Entry, git: Option<&GitStatus>) -> Option<FileStatus> {
    let git = git?;
    if entry.is_dir {
        git.folder(&entry.relative_path)
    } else {
        git.files.get(&entry.relative_path).copied()
    }
}

fn name_color(entry: &Entry, git: Option<&GitStatus>, selection: Selection) -> u32 {
    let colors = theme::colors();
    if let Some(change) = change(entry, git) {
        return colors.git.color(change);
    }
    // Ignored paths are greyed like VS Code's `target`; a change colour always wins.
    let ignored = git.is_some_and(|git| git.is_ignored(&entry.relative_path));
    // Without Git to say what is ignored, well-known build output fades by name.
    let output =
        entry.is_dir && git.is_none() && folder_kind_for(&entry.name) == FolderKind::Output;
    match (ignored, selection.is_selected(), output) {
        (true, _, _) => colors.git.ignored,
        (false, true, _) => colors.text,
        (false, false, true) => colors.git.ignored,
        (false, false, false) => colors.soft_text,
    }
}
