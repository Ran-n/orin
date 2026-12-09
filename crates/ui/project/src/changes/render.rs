/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/17 14:53:55.308915
+ Revised: 	2026/12/02 16:35:29.927460
*/

//! The Changes tab as drawn: a row per changed file (icon, name, folder, Git letter, line counts),
//! then the chosen file's diff (see `diff_pane`). Double-click a row to open it.

use super::{ChangedFile, ChangesEvent, ChangesView, Counting};
use crate::{
    controls::{icon, measured, reveals_focus},
    cursor::cursor_ring,
    file_icons::file_icon,
    selection::Selection,
    shared::SharedAccess,
    theme,
    widgets::empty_hint,
};
use gpui::{
    AnyElement, App, Context, Div, MouseButton, MouseDownEvent, SharedString, Stateful, Window,
    div, prelude::*, relative, rgb,
};
use orin_project::{FileStatus, LineChange};
use std::path::{Path, PathBuf};

const NO_AGENT: &str = "Select an agent to see the files it changed.";
const NO_FILES: &str = "This agent hasn't changed any files.";
const LOADING: &str = "Loading…";
const ALL_OUTSIDE: &str = "The files this agent changed are outside this project.";
const NO_CHANGES_LEFT: &str = "no changes left";
const LIST_SHARE: f32 = 0.4;

pub(super) fn slashed(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}

/// `+3 −1`, "binary", "not counted", or "no changes left" when the file matches the last commit again.
fn counts(change: Option<LineChange>) -> Div {
    let colors = theme::colors();
    let text = |value: String, color: u32| div().text_color(rgb(color)).child(value);
    let row = theme::row()
        .flex_shrink_0()
        .gap_1()
        .text_size(theme::scaled(theme::SMALL_TEXT));
    match change {
        Some(LineChange::Lines { added, removed }) => row
            .child(text(format!("+{added}"), colors.git.added))
            .child(text(format!("−{removed}"), colors.git.deleted)),
        Some(LineChange::Binary) => row.child(text("binary".into(), colors.muted)),
        Some(LineChange::Uncounted) => row.child(text("not counted".into(), colors.muted)),
        None => row.child(text(NO_CHANGES_LEFT.into(), colors.muted)),
    }
}

fn row_box(id: &str, selection: Selection) -> Stateful<Div> {
    let colors = theme::colors();
    theme::row()
        .id(SharedString::from(id.to_owned()))
        .relative()
        .h(theme::scaled(theme::ROW_HEIGHT))
        .flex_shrink_0()
        .px_3()
        .gap_2()
        .when(selection.is_selected(), |row| row.bg(rgb(colors.active)))
        .cursor_pointer()
        .hover(|style| style.bg(rgb(colors.hover)))
}

impl Render for ChangesView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let body = self.body(window, cx);
        match self.resolve_button(cx) {
            Some(button) => theme::column()
                .size_full()
                .child(theme::row().px_3().py_1().child(button))
                .child(div().flex_1().min_h_0().child(body))
                .into_any_element(),
            None => body,
        }
    }
}

impl ChangesView {
    /// The list and the chosen file's diff, or why there is none.
    fn body(&self, window: &Window, cx: &Context<Self>) -> AnyElement {
        if self.listing.is_none() {
            return empty_hint(NO_AGENT);
        }
        if self.files.is_empty() && self.error.is_none() {
            return empty_hint(self.empty_list_note(cx));
        }
        theme::column()
            .size_full()
            .child(self.file_list(window, cx))
            .children(self.chosen_file().map(|file| self.diff_header(file, cx)))
            .child(self.diff_body(cx))
            .into_any_element()
    }
}

impl ChangesView {
    /// Why no file is listed.
    pub(super) fn empty_list_note(&self, cx: &App) -> &'static str {
        match self.counting {
            _ if self.reported_count(cx) == 0 => NO_FILES,
            Counting::Awaited => LOADING,
            Counting::Done => ALL_OUTSIDE,
        }
    }

    /// Whether `path` can be opened: a deleted file has nothing to open, whether Git says so or,
    /// outside Git, the disk.
    pub(super) fn openable(&self, path: &Path, cx: &App) -> bool {
        let gone = self.files.iter().any(|file| file.path == path && file.gone);
        !self.closing(cx) && !gone && self.status(path, cx) != Some(FileStatus::Deleted)
    }

    /// The changed files, one row each; the chosen one is highlighted, and the arrow keys' marked.
    fn file_list(&self, window: &Window, cx: &Context<Self>) -> Stateful<Div> {
        let marked = self.cursor_row().filter(|_| self.focus.is_focused(window));
        let chosen = self.chosen_file().map(|file| file.path.clone());
        let rows: Vec<AnyElement> = self
            .files
            .iter()
            .enumerate()
            .map(|(index, file)| {
                let selection = Selection::from(chosen.as_deref() == Some(file.path.as_path()));
                self.file_row(file, selection, cx)
                    .when(marked == Some(index), |row| row.child(cursor_ring()))
                    .into_any_element()
            })
            .collect();
        let list = theme::column()
            .id("changes-list")
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::key_down))
            .on_action(cx.listener(Self::reveal_by_tab))
            .max_h(relative(LIST_SHARE))
            .flex_shrink_0()
            .overflow_y_scroll()
            .py_1();
        reveals_focus(list, &self.list_scroll).children(rows)
    }

    /// The file's Git letter, as Files shows it; `None` outside Git or once it matches again.
    pub(super) fn status(&self, path: &Path, cx: &App) -> Option<FileStatus> {
        self.project.read(cx).git.as_ref()?.files.get(path).copied()
    }

    fn file_row(
        &self,
        file: &ChangedFile,
        selection: Selection,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let id = format!("change:{}", slashed(&file.path));
        let name = file_name(&file.path);
        let (glyph, glyph_color) = file_icon(&name);
        let status = self.status(&file.path, cx);
        row_box(&id, selection)
            .child(icon(glyph, glyph_color))
            .child(file_name_cell(name, status))
            .child(folder_cell(&file.path))
            .children(status.map(status_letter))
            .map(|row| match (self.accepted(file), self.is_git()) {
                (true, _) => row.child(Self::accepted_cell()),
                (false, true) => row.child(counts(file.change)),
                (false, false) => row,
            })
            .child(measured(id, !self.closing(cx), &self.controls))
            .on_mouse_down(MouseButton::Left, press_row(file.path.clone(), cx))
    }
}

/// The file's own name, as shown in its row.
fn file_name(path: &Path) -> String {
    path.file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}

/// The file's name in the colour of its Git status, or the text colour when it has none.
fn file_name_cell(name: String, status: Option<FileStatus>) -> Div {
    let colors = theme::colors();
    let name_color = status.map_or(colors.text, |status| colors.git.color(status));
    div()
        .flex_shrink_0()
        .text_color(rgb(name_color))
        .child(name)
}

/// The file's folder, in the muted small text, taking the space the row leaves.
fn folder_cell(path: &Path) -> Div {
    let colors = theme::colors();
    let folder = path.parent().map(slashed).unwrap_or_default();
    theme::clipped(folder)
        .flex_1()
        .text_size(theme::scaled(theme::SMALL_TEXT))
        .text_color(rgb(colors.muted))
}

/// The Git letter of a changed file, in the colour of its status.
fn status_letter(status: FileStatus) -> Div {
    div()
        .flex_shrink_0()
        .text_color(rgb(theme::colors().git.color(status)))
        .child(status.letter())
}

/// A press on a row: a double click opens the file, a single one chooses it.
fn press_row(
    path: PathBuf,
    cx: &Context<ChangesView>,
) -> impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static {
    cx.listener(move |view, event: &MouseDownEvent, window, cx| {
        // As with any control, a press of the mouse leaves the keyboard where it is.
        window.prevent_default();
        view.cursor = Some(path.clone());
        if event.click_count == 1 {
            view.choose(path.clone(), cx);
        } else if view.openable(&path, cx) {
            cx.emit(ChangesEvent::Open(path.clone()));
        }
    })
}
