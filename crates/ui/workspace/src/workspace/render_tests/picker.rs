// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/24 11:25:49.122715
//+ Revised: 	2026/11/26 10:09:45.451715
// -----------------------------------------------------------------------------

//! What the folder picker's answers do, with a stand-in for the picker itself.

use super::{
    folder::{answer_until, edit_file, folder, open_folder, root_of, start_workers},
    open,
};
use crate::{
    folders::{Picked, testing},
    shared::SharedAccess,
    workspace::Workspace,
};
use gpui::{Entity, TestAppContext, VisualTestContext};
use orin_settings::WorkspaceSettings;
use std::path::{Path, PathBuf};

/// Ask for a folder, and have the picker answer `picked`.
fn pick(view: &Entity<Workspace>, picked: Picked, cx: &mut VisualTestContext) {
    cx.update(|window, cx| {
        testing::install(picked, cx);
        view.update(cx, |workspace, cx| workspace.pick_project(window, cx));
    });
    cx.run_until_parked();
}

fn root(view: &Entity<Workspace>, cx: &mut VisualTestContext) -> Option<PathBuf> {
    view.read_with(cx, |workspace, cx| {
        let model = workspace.project_model.read(cx);
        model.root().map(Path::to_path_buf)
    })
}

fn error(view: &Entity<Workspace>, cx: &mut VisualTestContext) -> Option<String> {
    view.read_with(cx, |workspace, cx| workspace.error(cx).map(str::to_owned))
}

#[gpui::test]
fn component_a_picked_folder_is_opened(cx: &mut TestAppContext) {
    let (view, cx, _store) = open(WorkspaceSettings::default(), cx);
    let files = folder();
    start_workers(&view, cx);
    pick(&view, Ok(Some(files.path().to_owned())), cx);
    view.read_with(cx, |workspace, cx| {
        assert!(!workspace.can_open_project(cx), "one folder at a time");
    });
    answer_until(&view, cx, |_, model| !model.loading);
    assert_eq!(root(&view, cx), root_of(files.path()));
    view.read_with(cx, |workspace, cx| assert!(workspace.can_open_project(cx)));
}

#[gpui::test]
fn component_a_cancelled_picker_changes_nothing(cx: &mut TestAppContext) {
    let (view, cx, _store) = open(WorkspaceSettings::default(), cx);
    let files = folder();
    open_folder(&view, files.path(), cx);
    pick(&view, Ok(None), cx);
    assert_eq!(root(&view, cx), root_of(files.path()));
    assert_eq!(error(&view, cx), None);
    view.read_with(cx, |workspace, cx| {
        assert!(!workspace.project_model.read(cx).loading)
    });
}

#[gpui::test]
fn component_a_picker_that_fails_says_what_to_do_instead(cx: &mut TestAppContext) {
    let (view, cx, _store) = open(WorkspaceSettings::default(), cx);
    pick(&view, Err("no dialog service".into()), cx);
    let shown = error(&view, cx).expect("the failure is shown");
    assert!(shown.contains("--project"), "{shown}");
    assert!(
        !shown.contains("dialog service"),
        "the cause is for the log: {shown}"
    );
}

#[gpui::test]
fn component_a_blocked_change_is_refused_before_the_picker_opens(cx: &mut TestAppContext) {
    let settings = WorkspaceSettings {
        selected_file: Some(PathBuf::from("a.rs")),
        ..WorkspaceSettings::default()
    };
    let (view, cx, _store) = open(settings, cx);
    let (files, other) = (folder(), folder());
    open_folder(&view, files.path(), cx);
    edit_file(&view, 0, cx);
    pick(&view, Ok(Some(other.path().to_owned())), cx);
    assert_eq!(root(&view, cx), root_of(files.path()));
    assert!(error(&view, cx).is_some_and(|error| error.contains("Save or reload")));
}

#[gpui::test]
fn component_a_closing_window_opens_no_folder(cx: &mut TestAppContext) {
    let (view, cx, _store) = open(WorkspaceSettings::default(), cx);
    view.update(cx, |workspace, cx| {
        workspace
            .shared
            .update(cx, |shared, _| shared.closing = true);
        assert_eq!(
            workspace.project_switch_blocked(cx),
            Some("Orin is closing.")
        );
        assert!(!workspace.can_open_project(cx));
    });
}

#[gpui::test]
fn regression_a_double_click_on_open_folder_asks_for_one_picker(cx: &mut TestAppContext) {
    // Each press asked, so two folder dialogs could open and the later choice win.
    for (settings, button) in [
        (
            WorkspaceSettings {
                page: Some(orin_settings::Page::Welcome),
                ..WorkspaceSettings::default()
            },
            "welcome-open-folder",
        ),
        (super::workbench(), "explorer-open-project"),
    ] {
        let (view, cx, _store) = open(settings, cx);
        cx.update(|_, cx| testing::install(Ok(None), cx));
        super::double_click(&view, button, cx);
        cx.run_until_parked();
        cx.update(|_, cx| assert_eq!(testing::times_asked(cx), 1, "{button}"));
    }
}
