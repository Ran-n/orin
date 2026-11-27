// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/23 18:18:25.596996
//+ Revised: 	2026/11/26 18:24:03.072582
// -----------------------------------------------------------------------------

//! The sidebar's Source Control: every changed file in the project, staged ones first, or why
//! there is nothing to list.

use crate::{
    controls::{icon, measured, reveals_focus},
    file_icons::file_icon,
    layout::{RowPadding, empty_hint, press_row, tab_look::file_name},
    project_model::{GitAnswer, ProjectModel},
    shared::SharedAccess,
    theme,
    workspace::Workspace,
};
use gpui::{AnyElement, Context, Div, SharedString, Stateful, div, prelude::*, rgb};
use orin_project::FileStatus;
use orin_settings::ViewerMode;
use std::{
    collections::BTreeSet,
    path::{Path, PathBuf},
};

const NOT_GIT: &str = "This folder isn't a Git repository.";
const NO_FOLDER: &str = "Open a folder to see its changes.";
const OPENING: &str = "Opening the folder…";
const READING: &str = "Reading Git status…";
const GIT_FAILED: &str = "Git status couldn't be read. Refresh to try again.";
const GIT_REFUSED: &str = "Orin was too busy to read Git status. Refresh to try again.";
const NO_CHANGES: &str = "No changes since the last commit.";

/// Why there are no changed files to list: no folder, one still opening, Git that hasn't answered
/// or can't, or a folder that isn't a repository.
fn no_git_hint(model: &ProjectModel) -> &'static str {
    if model.loading {
        return OPENING;
    }
    if model.project.is_none() {
        return NO_FOLDER;
    }
    match model.git_answer {
        GitAnswer::Awaited => READING,
        GitAnswer::Arrived => NOT_GIT,
        GitAnswer::Failed => GIT_FAILED,
        GitAnswer::Refused => GIT_REFUSED,
    }
}

fn slashed(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}

/// One group of the source-control list: its heading, the diff its rows open, and its files.
struct ScmGroup<'a> {
    title: &'static str,
    mode: ViewerMode,
    paths: &'a BTreeSet<PathBuf>,
}

/// The source-control id part for a list: `staged` or `changes`.
fn scm_group_name(mode: ViewerMode) -> &'static str {
    if mode == ViewerMode::Staged {
        "staged"
    } else {
        "changes"
    }
}

/// A source-control row as drawn, before it is made to open its diff on a press.
fn scm_row_frame(id: String) -> Stateful<Div> {
    let colors = theme::colors();
    theme::row()
        .id(SharedString::from(id))
        .relative()
        .h(theme::scaled(theme::ROW_HEIGHT))
        .px_3()
        .gap_2()
        .hover(|style| style.bg(rgb(colors.hover)))
}

/// The colour of a file's name: its Git colour, or the plain text colour when Git has none.
fn status_color(status: Option<FileStatus>) -> u32 {
    let colors = theme::colors();
    status.map_or(colors.text, |status| colors.git.color(status))
}

/// The file's name, in its Git colour.
fn name_cell(name: String, color: u32) -> Div {
    div().flex_shrink_0().text_color(rgb(color)).child(name)
}

/// The folder the file is in, clipped and muted beside its name.
fn folder_cell(folder: String) -> Div {
    theme::clipped(folder)
        .flex_1()
        .text_size(theme::scaled(theme::SMALL_TEXT))
        .text_color(rgb(theme::colors().muted))
}

/// Git's one-letter status for the file, in its colour.
fn scm_status_mark(status: FileStatus) -> Div {
    div()
        .text_color(rgb(theme::colors().git.color(status)))
        .child(status.letter())
}

impl Workspace {
    /// Every changed file in the project, staged ones first; a click opens its diff.
    pub(super) fn source_control(&self, cx: &Context<Self>) -> AnyElement {
        let model = self.project_model.read(cx);
        let Some(git) = model.git.as_ref() else {
            return empty_hint(no_git_hint(model));
        };
        if git.staged.is_empty() && git.unstaged.is_empty() {
            return empty_hint(NO_CHANGES);
        }
        let list = theme::column()
            .id("source-control")
            .size_full()
            .overflow_y_scroll()
            .py_1();
        reveals_focus(list, &self.page_scrolls.source_control)
            .children(self.scm_group(
                ScmGroup {
                    title: "Staged",
                    mode: ViewerMode::Staged,
                    paths: &git.staged,
                },
                cx,
            ))
            .children(self.scm_group(
                ScmGroup {
                    title: "Changes",
                    mode: ViewerMode::Unstaged,
                    paths: &git.unstaged,
                },
                cx,
            ))
            .into_any_element()
    }

    /// One group of the source-control list under its heading; empty when the group is.
    fn scm_group(&self, group: ScmGroup, cx: &Context<Self>) -> Vec<AnyElement> {
        let ScmGroup { title, mode, paths } = group;
        if paths.is_empty() {
            return Vec::new();
        }
        let mut rows = vec![self.scm_heading(title, paths.len())];
        rows.extend(paths.iter().map(|path| self.scm_row(path, mode, cx)));
        rows
    }

    fn scm_heading(&self, title: &str, count: usize) -> AnyElement {
        let colors = theme::colors();
        theme::row()
            .h(theme::scaled(theme::ROW_HEIGHT))
            .px_3()
            .gap_2()
            .text_size(theme::scaled(theme::TINY_TEXT))
            .text_color(rgb(colors.soft_text))
            .child(title.to_uppercase())
            .child(div().text_color(rgb(colors.muted)).child(count.to_string()))
            .into_any_element()
    }

    fn scm_row(&self, path: &Path, mode: ViewerMode, cx: &Context<Self>) -> AnyElement {
        let id = format!("scm:{}:{}", scm_group_name(mode), slashed(path));
        let name = file_name(path);
        let folder = path.parent().map(slashed).unwrap_or_default();
        let status = self.file_status(path, cx);
        let (glyph, glyph_color) = file_icon(&name);
        let name_color = status_color(status);
        let target = path.to_path_buf();
        let row = scm_row_frame(id.clone())
            .child(icon(glyph, glyph_color))
            .child(name_cell(name, name_color))
            .child(folder_cell(folder))
            .children(status.map(scm_status_mark))
            .child(measured(id, !self.closing(cx), &self.controls));
        press_row(row, RowPadding::THREE, cx, move |view, _, cx| {
            view.open_diff_tab(target.clone(), mode, cx)
        })
        .into_any_element()
    }

    /// Git's status for `path`, when the project is a repository and the file has one.
    fn file_status(&self, path: &Path, cx: &Context<Self>) -> Option<FileStatus> {
        self.project_model
            .read(cx)
            .git
            .as_ref()
            .and_then(|git| git.files.get(path).copied())
    }
}

#[cfg(test)]
mod tests {
    use super::{GIT_FAILED, GIT_REFUSED, NO_FOLDER, NOT_GIT, OPENING, READING, no_git_hint};
    use crate::{
        project_model::{GitAnswer, ProjectModel},
        shared::Shared,
    };
    use gpui::{AppContext, TestAppContext};
    use orin_project::Project;
    use orin_settings::WorkspaceSettings;

    #[gpui::test]
    fn regression_source_control_says_why_it_lists_nothing(cx: &mut TestAppContext) {
        let folder = tempfile::tempdir().expect("a temporary folder");
        let shared = cx.new(|_| Shared::new(WorkspaceSettings::default(), None));
        let (sender, _receiver) = crate::events::channel();
        let model = cx.new(|_| ProjectModel::new(shared, sender));
        model.update(cx, |model, _| {
            assert_eq!(no_git_hint(model), NO_FOLDER);
            model.loading = true;
            assert_eq!(no_git_hint(model), OPENING);
            model.loading = false;
            model.project = Some(Project::open(folder.path()).expect("the folder opens"));
            assert_eq!(no_git_hint(model), READING);
            model.git_answer = GitAnswer::Arrived;
            assert_eq!(no_git_hint(model), NOT_GIT);
            model.git_answer = GitAnswer::Failed;
            assert_eq!(no_git_hint(model), GIT_FAILED);
            // A read no worker took isn't Git that failed.
            model.git_answer = GitAnswer::Refused;
            assert_eq!(no_git_hint(model), GIT_REFUSED);
        });
    }
}
