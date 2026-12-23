/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 17:25:40.331983
+ Revised: 	2026/12/23 17:25:40.331983
*/

//! Several projects open at once: switching between them, their list and tabs, and closing one.

use super::{
    draw,
    folder::{add_agent, answer_until, folder, open_folder, root_of, start_workers},
    has, open,
};
use crate::{
    shared::SharedAccess,
    workspace::{Held, Workspace, holding::FolderChange},
};
use gpui::{Entity, TestAppContext, VisualTestContext};
use orin_agents::AgentStatus;
use orin_process::launch::native_path;
use orin_settings::{AgentsPlacement, LayoutKind, Page, SidebarView, WorkspaceSettings};
use std::path::{Path, PathBuf};
use tempfile::TempDir;

/// Show the project at `path`, and wait until it is.
fn switch(view: &Entity<Workspace>, path: &Path, cx: &mut VisualTestContext) {
    view.update(cx, |workspace, cx| {
        workspace.open_project(path.to_owned(), cx);
        assert!(workspace.project_model.read(cx).loading, "nothing holds it");
    });
    answer_until(view, cx, |_, model| !model.loading);
    cx.run_until_parked();
}

/// A window with two projects open, the second shown; the first left with an agent in `status`.
fn two_projects(
    (status, kind): (AgentStatus, LayoutKind),
    cx: &mut TestAppContext,
) -> (Entity<Workspace>, &mut VisualTestContext, [TempDir; 3]) {
    let mut settings = WorkspaceSettings::default();
    settings.layout.kind = kind;
    let (view, cx, store) = open(settings, cx);
    let (first, second) = (folder(), folder());
    open_folder(&view, first.path(), cx);
    add_agent(&view, status, cx);
    start_workers(&view, cx);
    switch(&view, second.path(), cx);
    (view, cx, [store, first, second])
}

fn shown(view: &Entity<Workspace>, cx: &mut VisualTestContext) -> Option<PathBuf> {
    view.read_with(cx, |workspace, cx| {
        let root = workspace.project_model.read(cx).root();
        root.map(Path::to_path_buf)
    })
}

fn native(folder: &TempDir) -> PathBuf {
    native_path(&root_of(folder.path()).expect("the folder's root"))
}

#[gpui::test]
fn component_a_working_agent_goes_on_while_another_project_is_shown(cx: &mut TestAppContext) {
    let (view, cx, folders) = two_projects((AgentStatus::Working, LayoutKind::Supervisor), cx);
    assert_eq!(shown(&view, cx), root_of(folders[2].path()));
    view.read_with(cx, |workspace, cx| {
        let list = workspace.agent_list.read(cx);
        assert_eq!(list.project_count(), 0, "none in the one shown");
        assert_eq!(list.sessions().len(), 1, "the other's still runs");
        assert_eq!(workspace.held, None);
        assert_eq!(workspace.settings(cx).open_projects.len(), 2);
    });
    let ids = draw(&view, 1440., cx);
    assert!(has(&ids, "project-row-0") && has(&ids, "project-row-1"));
    switch(&view, folders[1].path(), cx);
    view.read_with(cx, |workspace, cx| {
        assert_eq!(workspace.agent_list.read(cx).project_count(), 1);
        assert_eq!(workspace.settings(cx).open_projects.len(), 2);
    });
}

#[gpui::test]
fn component_each_project_keeps_its_own_open_files(cx: &mut TestAppContext) {
    let (view, cx, folders) = two_projects((AgentStatus::Ready, LayoutKind::Supervisor), cx);
    view.update(cx, |workspace, cx| {
        assert_eq!(workspace.settings(cx).selected_file, None);
        workspace.select_file(PathBuf::from("a.rs"), cx);
    });
    switch(&view, folders[1].path(), cx);
    view.read_with(cx, |workspace, cx| {
        assert_eq!(workspace.settings(cx).selected_file, None);
    });
    switch(&view, folders[2].path(), cx);
    view.read_with(cx, |workspace, cx| {
        let file = workspace.settings(cx).selected_file.clone();
        assert_eq!(file, Some(PathBuf::from("a.rs")));
    });
}

#[gpui::test]
fn component_layouts_without_the_list_show_the_projects_as_tabs(cx: &mut TestAppContext) {
    let (view, cx, _folders) = two_projects((AgentStatus::Ready, LayoutKind::MissionControl), cx);
    let ids = draw(&view, 1440., cx);
    assert!(has(&ids, "project-tab-0") && has(&ids, "close-project-tab-1"));
    view.read_with(cx, |workspace, cx| {
        let showing = workspace.settings(cx).layout.mission.showing_agent;
        assert!(!showing, "All agents stays");
    });
    view.update(cx, |workspace, cx| {
        workspace.edit_settings(cx, |settings| settings.layout.kind = LayoutKind::Workbench)
    });
    assert!(has(&draw(&view, 1440., cx), "project-tab-0"));
}

#[gpui::test]
fn component_closing_the_project_shown_goes_to_its_neighbour_then_welcome(cx: &mut TestAppContext) {
    let (view, cx, folders) = two_projects((AgentStatus::Ready, LayoutKind::Supervisor), cx);
    view.update(cx, |workspace, cx| workspace.close_project(cx));
    answer_until(&view, cx, |_, model| !model.loading);
    assert_eq!(shown(&view, cx), root_of(folders[1].path()));
    view.read_with(cx, |workspace, cx| {
        assert_eq!(
            workspace.agent_list.read(cx).project_count(),
            1,
            "its agent"
        );
        assert_eq!(workspace.settings(cx).page, None);
    });
    assert!(
        !has(&draw(&view, 1440., cx), "project-row-0"),
        "one is no list"
    );
    view.update(cx, |workspace, cx| workspace.close_project(cx));
    answer_until(&view, cx, |_, model| !model.loading);
    assert_eq!(shown(&view, cx), None);
    view.read_with(cx, |workspace, cx| {
        assert_eq!(workspace.settings(cx).page, Some(Page::Welcome));
        assert!(workspace.settings(cx).open_projects.is_empty());
    });
}

#[gpui::test]
fn component_closing_a_project_not_shown_asks_while_its_agent_works(cx: &mut TestAppContext) {
    let (view, cx, folders) = two_projects((AgentStatus::Working, LayoutKind::Supervisor), cx);
    let first = native(&folders[1]);
    let change = FolderChange::CloseAside(first.clone());
    view.update(cx, |workspace, cx| {
        workspace.close_project_at(&first, cx);
        assert_eq!(workspace.held, Some(Held::FolderChange(change.clone())));
        assert_eq!(workspace.settings(cx).open_projects.len(), 2);
    });
    assert!(has(&draw(&view, 1440., cx), "stop-agents-continue"));
    view.update(cx, |workspace, cx| {
        workspace.stop_agents_and_change(change, cx);
        assert_eq!(workspace.settings(cx).open_projects.len(), 1);
        assert!(workspace.agent_list.read(cx).sessions().is_empty());
    });
    assert_eq!(shown(&view, cx), root_of(folders[2].path()), "it stays");
}

#[gpui::test]
fn component_the_project_menu_lists_the_other_open_projects(cx: &mut TestAppContext) {
    let (view, cx, _folders) = two_projects((AgentStatus::Ready, LayoutKind::Supervisor), cx);
    draw(&view, 1440., cx);
    cx.update(|window, cx| {
        view.update(cx, |workspace, cx| {
            let press =
                crate::menus::MenuPress::new(crate::menus::Menu::Project, "project-menu-button");
            workspace.toggle_menu(press, window, cx)
        })
    });
    let ids = draw(&view, 1440., cx);
    assert!(has(&ids, "project-menu-show-0"));
    assert!(!has(&ids, "project-menu-show-1"), "not the one shown");
}

#[gpui::test]
fn component_ctrl_j_goes_on_to_the_project_that_needs_you(cx: &mut TestAppContext) {
    let (view, cx, folders) =
        two_projects((AgentStatus::WaitingPermission, LayoutKind::Supervisor), cx);
    let next = view.update(cx, |workspace, cx| workspace.project_needing_you_next(cx));
    assert_eq!(next, Some(native(&folders[1])));
}

#[gpui::test]
fn component_a_mission_control_tab_comes_back_with_its_project(cx: &mut TestAppContext) {
    let (view, cx, folders) = two_projects((AgentStatus::Ready, LayoutKind::MissionControl), cx);
    switch(&view, folders[1].path(), cx);
    view.update(cx, |workspace, cx| workspace.open_agent_tab(0, cx));
    assert!(has(&draw(&view, 1440., cx), "mission-tab-0"));
    switch(&view, folders[2].path(), cx);
    let ids = draw(&view, 1440., cx);
    assert!(
        !has(&ids, "mission-tab-0"),
        "the other project has no agent"
    );
    view.read_with(cx, |workspace, cx| {
        assert!(!workspace.settings(cx).layout.mission.showing_agent);
    });
    switch(&view, folders[1].path(), cx);
    assert!(has(&draw(&view, 1440., cx), "mission-tab-0"), "still open");
}

#[gpui::test]
fn component_conversations_as_editor_tabs_list_the_projects_in_the_sidebar(
    cx: &mut TestAppContext,
) {
    let (view, cx, folders) = two_projects((AgentStatus::Ready, LayoutKind::Workbench), cx);
    view.update(cx, |workspace, cx| {
        workspace.edit_settings(cx, |settings| {
            settings.layout.workbench.agents_as = AgentsPlacement::EditorTabs;
            settings.layout.workbench.view = SidebarView::Agents;
        })
    });
    let ids = draw(&view, 1440., cx);
    assert!(has(&ids, "project-row-0") && has(&ids, "project-row-1"));
    switch(&view, folders[1].path(), cx);
    draw(&view, 1440., cx);
    view.read_with(cx, |workspace, cx| {
        assert_eq!(workspace.open_conversations(cx).len(), 1, "its own tab");
    });
}
