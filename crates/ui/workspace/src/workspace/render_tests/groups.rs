// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/23 17:22:35.692600
//+ Revised: 	2026/11/25 19:51:12.335935
// -----------------------------------------------------------------------------

//! Workbench's editor groups: unsaved edits outlive closing tabs, and both groups' files stay in
//! reach in the other layouts.

use super::{
    draw, edit,
    folder::{edit_file, folder, keeps_edit, open_folder, start_workers},
    has, open,
    steps::split_groups,
    workbench,
};
use crate::{
    menus::{Menu, MenuPress},
    shared::SharedAccess,
    workspace::Workspace,
};
use gpui::{Entity, TestAppContext, VisualTestContext};
use orin_settings::{AgentsPlacement, LayoutKind, SplitDirection, ViewerMode, WorkspaceSettings};
use std::path::PathBuf;

/// The editor split, with `a.rs` in the first group and `b.md` in the second.
fn split() -> WorkspaceSettings {
    let mut settings = split_groups();
    settings.layout.workbench.agents_as = AgentsPlacement::Column;
    settings
}

/// One group with `a.rs` and `c.rs`, `a.rs` shown.
fn two_tabs() -> WorkspaceSettings {
    let mut settings = workbench();
    settings.layout.workbench.groups.tabs[0] = vec![PathBuf::from("a.rs"), PathBuf::from("c.rs")];
    settings.selected_file = Some(PathBuf::from("a.rs"));
    settings
}

fn close(view: &Entity<Workspace>, group: usize, file: &str, cx: &mut VisualTestContext) {
    view.update(cx, |workspace, cx| {
        workspace.close_editor_tab(group, PathBuf::from(file), cx)
    });
}

fn enabled(view: &Entity<Workspace>, id: &str, cx: &mut VisualTestContext) -> Option<bool> {
    view.read_with(cx, |workspace, _| {
        let controls = workspace.controls.borrow();
        controls.get(id).map(|control| control.enabled)
    })
}

#[gpui::test]
fn regression_closing_the_first_groups_last_tab_keeps_the_other_groups_edits(
    cx: &mut TestAppContext,
) {
    let (view, cx, _store) = open(split(), cx);
    let files = folder();
    open_folder(&view, files.path(), cx);
    edit_file(&view, 1, cx);
    close(&view, 0, "a.rs", cx);
    assert!(keeps_edit(&view, 1, cx), "the edit is still in its editor");
    view.read_with(cx, |workspace, cx| {
        let groups = &workspace.settings(cx).layout.workbench.groups;
        assert_eq!(groups.split, Some(SplitDirection::Down), "refused");
        assert_eq!(groups.tabs[0], [PathBuf::from("a.rs")]);
        let error = workspace.error(cx).expect("it says why");
        assert!(error.contains("other group"), "{error}");
    });
}

#[gpui::test]
fn regression_a_move_the_edits_held_leaves_the_tabs_where_they_were(cx: &mut TestAppContext) {
    let mut settings = split();
    // Open without a tab of its own, so the checks before the move don't see it.
    settings.selected_file = Some(PathBuf::from("c.rs"));
    let (view, cx, _store) = open(settings, cx);
    let files = folder();
    open_folder(&view, files.path(), cx);
    // A group shows its file once a worker reads it.
    start_workers(&view, cx);
    edit_file(&view, 0, cx);
    let before = view.read_with(cx, |workspace, cx| workspace.settings(cx).clone());
    close(&view, 0, "a.rs", cx);
    assert!(keeps_edit(&view, 0, cx));
    view.read_with(cx, |workspace, cx| {
        assert_eq!(*workspace.settings(cx), before, "the settings went back");
        assert!(workspace.error(cx).is_some(), "it says why");
        let second = workspace.code_view_for(1).read(cx);
        let shown = second.showing.shown.as_ref().map(|(path, _)| path.clone());
        assert_eq!(shown, Some(PathBuf::from("b.md")), "the other group too");
    });
}

#[gpui::test]
fn regression_closing_a_tab_behind_an_edited_file_keeps_its_edits(cx: &mut TestAppContext) {
    let (view, cx, _store) = open(two_tabs(), cx);
    let files = folder();
    open_folder(&view, files.path(), cx);
    edit_file(&view, 0, cx);
    view.update(cx, |workspace, cx| {
        // The edited file was switched to its diff and back.
        workspace.code_view.update(cx, |code, cx| {
            code.set_viewer_mode(ViewerMode::Unstaged, cx);
            code.set_viewer_mode(ViewerMode::File, cx);
        });
    });
    close(&view, 0, "c.rs", cx);
    assert!(keeps_edit(&view, 0, cx));
    view.read_with(cx, |workspace, cx| {
        let tabs = &workspace.settings(cx).layout.workbench.groups.tabs[0];
        assert_eq!(tabs, &[PathBuf::from("a.rs")], "the other tab closed");
    });
}

#[gpui::test]
fn regression_a_diff_is_shown_only_for_the_file_that_opened(cx: &mut TestAppContext) {
    let (view, cx, _store) = open(two_tabs(), cx);
    let files = folder();
    open_folder(&view, files.path(), cx);
    edit_file(&view, 0, cx);
    view.update(cx, |workspace, cx| {
        workspace.open_diff_tab(PathBuf::from("c.rs"), ViewerMode::Unstaged, cx);
        let settings = workspace.settings(cx);
        assert_eq!(settings.selected_file, Some(PathBuf::from("a.rs")));
        assert_eq!(settings.viewer_mode, ViewerMode::File, "not a.rs's diff");
    });
}

#[gpui::test]
fn component_opening_an_edited_file_again_shows_it_without_an_error(cx: &mut TestAppContext) {
    let (view, cx, _store) = open(two_tabs(), cx);
    let files = folder();
    open_folder(&view, files.path(), cx);
    edit_file(&view, 0, cx);
    view.update(cx, |workspace, cx| {
        assert!(workspace.open_in_group(0, PathBuf::from("a.rs"), cx));
        assert_eq!(workspace.error(cx), None);
    });
    assert!(keeps_edit(&view, 0, cx));
}

#[gpui::test]
fn regression_the_documents_region_shows_both_groups(cx: &mut TestAppContext) {
    let mut settings = split();
    settings.layout.kind = LayoutKind::Supervisor;
    settings.layout.workbench.groups.focused = 1;
    let (view, cx, _store) = open(settings, cx);
    let ids = draw(&view, 1440., cx);
    for id in [
        "editor-tab:a.rs",
        "editor-tab-2:b.md",
        "markdown-preview-toggle",
    ] {
        assert!(has(&ids, id), "{id}: the focused group's file is shown");
    }
    assert_eq!(enabled(&view, "editor-actions", cx), Some(true));
    cx.update(|_, cx| {
        view.update(cx, |workspace, cx| {
            workspace.focus_group(0, cx);
            let active = workspace.active_code(cx).entity_id();
            assert_eq!(active, workspace.code_view.entity_id());
        })
    });
    let ids = draw(&view, 1440., cx);
    assert!(!has(&ids, "markdown-preview-toggle"), "a.rs is shown now");
}

#[gpui::test]
fn regression_a_file_only_in_the_second_group_still_has_its_region(cx: &mut TestAppContext) {
    let mut settings = split();
    settings.layout.kind = LayoutKind::Supervisor;
    settings.layout.workbench.groups.tabs[0].clear();
    settings.selected_file = None;
    let (view, cx, _store) = open(settings, cx);
    let ids = draw(&view, 1440., cx);
    assert!(has(&ids, "region-documents") && has(&ids, "editor-tab-2:b.md"));
    assert_eq!(enabled(&view, "toggle-documents", cx), Some(true));
}

#[gpui::test]
fn regression_a_layout_without_editor_groups_offers_no_split(cx: &mut TestAppContext) {
    let mut settings = two_tabs();
    settings.layout.kind = LayoutKind::Supervisor;
    let (view, cx, _store) = open(settings, cx);
    draw(&view, 1440., cx);
    let menu = Menu::Tab {
        group: 0,
        path: PathBuf::from("a.rs"),
    };
    let toggle = |cx: &mut VisualTestContext| {
        cx.update(|window, cx| {
            view.update(cx, |workspace, cx| {
                let press = MenuPress::new(menu.clone(), "editor-tab:a.rs");
                workspace.toggle_menu(press, window, cx)
            })
        })
    };
    toggle(cx);
    draw(&view, 1440., cx);
    assert_eq!(enabled(&view, "tab-split-right", cx), Some(false));
    toggle(cx);
    edit(&view, cx, |settings| {
        settings.layout.kind = LayoutKind::Workbench
    });
    draw(&view, 1440., cx);
    toggle(cx);
    draw(&view, 1440., cx);
    assert_eq!(enabled(&view, "tab-split-right", cx), Some(true));
}
