// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/23 18:18:04.183636
//+ Revised: 	2026/11/23 18:18:04.183636
// -----------------------------------------------------------------------------

//! The files agents report changing: a reported change opens where the layout shows changes.

use super::{
    folder::{folder, open_folder},
    open, workbench,
};
use crate::{agent_list::AgentListEvent, shared::SharedAccess, workspace::Workspace};
use gpui::{Entity, TestAppContext, VisualTestContext};
use orin_project::GitStatus;
use orin_settings::{LayoutKind, ReviewTab, ViewerMode, WorkspaceSettings};
use std::path::PathBuf;

/// Workbench with `a.rs` open.
fn file_open() -> WorkspaceSettings {
    let mut settings = workbench();
    settings.selected_file = Some(PathBuf::from("a.rs"));
    settings
}

fn report(view: &Entity<Workspace>, path: PathBuf, cx: &mut VisualTestContext) {
    view.update(cx, |workspace, cx| {
        workspace
            .agent_list
            .update(cx, |_, cx| cx.emit(AgentListEvent::ReviewChange(path)))
    });
    cx.run_until_parked();
}

#[gpui::test]
fn regression_a_reported_change_opens_in_workbenchs_editor(cx: &mut TestAppContext) {
    let (view, cx, _store) = open(file_open(), cx);
    let files = folder();
    open_folder(&view, files.path(), cx);
    report(&view, PathBuf::from("b.md"), cx);
    view.read_with(cx, |workspace, cx| {
        let settings = workspace.settings(cx);
        assert_eq!(settings.selected_file, Some(PathBuf::from("b.md")));
        assert_eq!(settings.viewer_mode, ViewerMode::File, "outside Git");
    });
    view.update(cx, |workspace, cx| {
        workspace
            .project_model
            .update(cx, |model, _| model.git = Some(GitStatus::default()))
    });
    report(&view, files.path().join("c.rs"), cx);
    view.read_with(cx, |workspace, cx| {
        let settings = workspace.settings(cx);
        assert_eq!(settings.selected_file, Some(PathBuf::from("c.rs")));
        assert_eq!(settings.viewer_mode, ViewerMode::Unstaged, "its diff");
    });
}

#[gpui::test]
fn component_a_reported_change_shows_in_changes_where_there_is_a_review(cx: &mut TestAppContext) {
    let mut settings = file_open();
    settings.layout.kind = LayoutKind::Supervisor;
    let (view, cx, _store) = open(settings, cx);
    let files = folder();
    open_folder(&view, files.path(), cx);
    report(&view, PathBuf::from("b.md"), cx);
    view.read_with(cx, |workspace, cx| {
        assert_eq!(workspace.open_review_tab(cx), ReviewTab::Changes);
        let file = workspace.settings(cx).selected_file.clone();
        assert_eq!(file, Some(PathBuf::from("a.rs")), "the document stays");
    });
}
