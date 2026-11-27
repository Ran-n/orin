// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/23 17:22:36.553969
//+ Revised: 	2026/11/25 21:05:28.315504
// -----------------------------------------------------------------------------

//! Strips of tabs: any number of tabs stays readable, scrolls, and leaves the actions beside it.

use super::{
    double_click, draw,
    folder::{add_agent, folder, open_folder},
    open, workbench,
};
use crate::{shared::SharedAccess, workspace::Workspace};
use gpui::{Entity, TestAppContext, VisualTestContext};
use orin_agents::AgentStatus;
use orin_settings::{AgentsPlacement, LayoutKind, WorkspaceSettings};
use std::path::PathBuf;
use tempfile::TempDir;

/// More tabs than fit any window, `a.rs` shown.
fn many_tabs() -> WorkspaceSettings {
    let mut settings = workbench();
    let tabs = &mut settings.layout.workbench.groups.tabs[0];
    tabs.push(PathBuf::from("a.rs"));
    tabs.extend((0..30).map(|index| PathBuf::from(format!("file-{index}.rs"))));
    settings.selected_file = Some(PathBuf::from("a.rs"));
    settings
}

#[gpui::test]
fn regression_many_tabs_scroll_and_leave_the_actions_on_screen(cx: &mut TestAppContext) {
    for kind in [LayoutKind::Supervisor, LayoutKind::Workbench] {
        let mut settings = many_tabs();
        settings.layout.kind = kind;
        let (view, cx, _store) = open(settings, cx);
        draw(&view, 1440., cx);
        view.read_with(cx, |workspace, _| {
            let controls = workspace.controls.borrow();
            let tab = &controls["editor-tab:file-0.rs"];
            let shown = &controls["editor-tab:a.rs"];
            assert!(
                tab.width > shown.width,
                "{kind:?}: a longer name keeps a wider tab: {} and {}",
                tab.width,
                shown.width
            );
            let actions = &controls["editor-actions"];
            let right = actions.x + actions.width;
            assert!(right <= 1440., "{kind:?}: the actions end at {right}");
            let last = controls.contains_key("editor-tab:file-29.rs");
            assert!(!last, "{kind:?}: the rest scroll");
        });
    }
}

#[gpui::test]
fn regression_a_tab_opened_past_the_edge_scrolls_into_view(cx: &mut TestAppContext) {
    let (view, cx, _store) = open(many_tabs(), cx);
    draw(&view, 1440., cx);
    view.update(cx, |workspace, cx| {
        workspace.select_file(PathBuf::from("file-29.rs"), cx)
    });
    draw(&view, 1440., cx);
    draw(&view, 1440., cx);
    view.read_with(cx, |workspace, _| {
        let controls = workspace.controls.borrow();
        let tab = &controls["editor-tab:file-29.rs"];
        let actions = &controls["editor-actions"];
        assert!(
            tab.x + tab.width <= actions.x + 1.,
            "{} {}",
            tab.x,
            actions.x
        );
    });
}

#[gpui::test]
fn a_very_long_name_is_clipped_to_the_widest_tab(cx: &mut TestAppContext) {
    let mut settings = workbench();
    let long = PathBuf::from(format!("{}.rs", "long-name-".repeat(20)));
    settings.layout.workbench.groups.tabs[0].push(long.clone());
    settings.selected_file = Some(long.clone());
    let (view, cx, _store) = open(settings, cx);
    draw(&view, 1440., cx);
    view.read_with(cx, |workspace, _| {
        let controls = workspace.controls.borrow();
        let tab = &controls[&format!("editor-tab:{}", long.display())];
        assert!(tab.width <= 225., "{}", tab.width);
    });
}

#[gpui::test]
fn regression_the_open_tab_stays_whole_when_its_strip_narrows(cx: &mut TestAppContext) {
    // A button that appeared beside the strip cut off the open tab's close button.
    let (view, cx, _store) = open(many_tabs(), cx);
    view.update(cx, |workspace, cx| {
        workspace.select_file(PathBuf::from("file-29.rs"), cx)
    });
    for _ in 0..2 {
        draw(&view, 1440., cx);
    }
    for _ in 0..3 {
        draw(&view, 1300., cx);
    }
    view.read_with(cx, |workspace, _| {
        let controls = workspace.controls.borrow();
        let tab = &controls["editor-tab:file-29.rs"];
        let actions = &controls["editor-actions"];
        assert!(
            tab.x + tab.width <= actions.x + 1.,
            "{} {}",
            tab.x + tab.width,
            actions.x
        );
    });
}

/// A window in `settings` with two agents, whose tabs are as wide as each other.
fn two_agents(
    settings: WorkspaceSettings,
    cx: &mut TestAppContext,
) -> (Entity<Workspace>, &mut VisualTestContext, [TempDir; 2]) {
    let (view, cx, store) = open(settings, cx);
    let files = folder();
    open_folder(&view, files.path(), cx);
    for _ in 0..2 {
        add_agent(&view, AgentStatus::Ready, cx);
    }
    (view, cx, [store, files])
}

#[gpui::test]
fn regression_a_double_click_closes_one_conversation_tab(cx: &mut TestAppContext) {
    // The next tab moved under the pointer, and the second press closed that one too.
    let mut settings = workbench();
    settings.layout.workbench.agents_as = AgentsPlacement::EditorTabs;
    let (view, cx, _folders) = two_agents(settings, cx);
    double_click(&view, "close-conversation-tab-0", cx);
    view.read_with(cx, |workspace, cx| {
        let left = workspace.open_conversations(cx);
        assert_eq!(left.len(), 1, "{left:?}");
    });
}

#[gpui::test]
fn regression_a_double_click_closes_one_mission_tab(cx: &mut TestAppContext) {
    // The next tab moved under the pointer, and the second press closed that one too.
    let mut settings = WorkspaceSettings::default();
    settings.layout.kind = LayoutKind::MissionControl;
    let (view, cx, _folders) = two_agents(settings, cx);
    view.update(cx, |workspace, cx| {
        workspace.open_agent_tab(0, cx);
        workspace.open_agent_tab(1, cx);
    });
    double_click(&view, "close-mission-tab-0", cx);
    view.read_with(cx, |workspace, _| {
        assert_eq!(workspace.mission.tabs.len(), 1);
    });
}

#[gpui::test]
fn regression_a_double_click_closes_one_file_tab(cx: &mut TestAppContext) {
    // The next tab moved under the pointer, and the second press closed that one too.
    let mut settings = workbench();
    settings.layout.workbench.groups.tabs[0] =
        vec![PathBuf::from("a/mod.rs"), PathBuf::from("b/mod.rs")];
    settings.selected_file = Some(PathBuf::from("a/mod.rs"));
    let (view, cx, _store) = open(settings, cx);
    double_click(&view, "close-editor-tab:a/mod.rs", cx);
    view.read_with(cx, |workspace, cx| {
        let left = &workspace.settings(cx).layout.workbench.groups.tabs[0];
        assert_eq!(left, &[PathBuf::from("b/mod.rs")]);
    });
}
