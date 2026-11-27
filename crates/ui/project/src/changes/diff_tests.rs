// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/23 21:05:30.284336
//+ Revised: 	2026/11/24 05:00:31.605617
// -----------------------------------------------------------------------------

//! How the Changes tab's text is coloured: a diff in Git, the file as it is outside it.

use super::{
    ChangesView,
    tests::{agent, view},
};
use crate::{diff_view::LineKind, project_model::GitAnswer};
use gpui::{Entity, TestAppContext};
use orin_project::GitStatus;

/// A text whose first lines a diff has as a removed and an added one.
const TEXT: &str = "- one
+ two
";

/// The kinds of `TEXT`'s lines as `view` shows it.
fn kinds(view: &Entity<ChangesView>, cx: &mut TestAppContext) -> Vec<LineKind> {
    let session = view.entity_id();
    view.update(cx, |view, cx| {
        view.set_agent(Some(agent(session, &["list.md"])), cx);
        view.diff_loaded(Ok(TEXT.into()), cx);
        view.diff.lines().iter().map(|line| line.kind).collect()
    })
}

#[gpui::test]
fn regression_outside_git_a_files_bullets_are_not_removed_lines(cx: &mut TestAppContext) {
    // The file as it is was drawn as a diff: its bullets red, its `+` lines green.
    let view = view(cx);
    assert_eq!(kinds(&view, cx), [LineKind::Context, LineKind::Context]);
}

#[gpui::test]
fn component_in_git_the_text_is_drawn_as_a_diff(cx: &mut TestAppContext) {
    let view = view(cx);
    let model = view.read_with(cx, |view, _| view.project.clone());
    model.update(cx, |model, _| {
        model.git = Some(GitStatus::default());
        model.git_answer = GitAnswer::Arrived;
    });
    assert_eq!(kinds(&view, cx), [LineKind::Removed, LineKind::Added]);
}
