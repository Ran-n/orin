// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 13:04:29.558461
//+ Revised: 	2026/11/18 13:04:29.558461
// -----------------------------------------------------------------------------

//! Steps the layout tests share: each one drives the window the way a user would, then checks
//! what it draws.

use super::{draw, edit, has, workbench};
use crate::{regions::strategy, shared::SharedAccess, workspace::Workspace};
use gpui::{Entity, VisualTestContext};
use orin_settings::{
    AgentsPlacement, LayoutKind, RegionId, SidebarView, SplitDirection, WorkspaceSettings,
};
use std::path::PathBuf;

/// Shows each sidebar view in turn: it is made visible and its sidebar … menu is drawn.
pub(super) fn each_sidebar_view_has_its_menu(view: &Entity<Workspace>, cx: &mut VisualTestContext) {
    for shown in [
        SidebarView::SourceControl,
        SidebarView::Agents,
        SidebarView::Explorer,
    ] {
        view.update(cx, |workspace, cx| workspace.show_view(shown, cx));
        let ids = draw(view, 1280., cx);
        assert!(has(&ids, "region-menu-sidebar"), "the sidebar's … menu");
        view.read_with(cx, |workspace, cx| {
            let workbench = &workspace.settings(cx).layout.workbench;
            assert_eq!((workbench.view, workbench.sidebar.visible), (shown, true));
        });
    }
}

/// Shows All agents in the current layout.
pub(super) fn show_all(view: &Entity<Workspace>, cx: &mut VisualTestContext) {
    view.update(cx, |workspace, cx| {
        let kind = workspace.settings(cx).layout.kind;
        strategy(kind).show_all_agents(workspace, cx)
    })
}

/// The workbench split down the middle, a file in each group, and the agents as editor tabs.
pub(super) fn split_groups() -> WorkspaceSettings {
    let mut settings = workbench();
    let groups = &mut settings.layout.workbench.groups;
    groups.split = Some(SplitDirection::Down);
    groups.tabs = [vec![PathBuf::from("a.rs")], vec![PathBuf::from("b.md")]];
    groups.second.selected_file = Some(PathBuf::from("b.md"));
    settings.selected_file = Some(PathBuf::from("a.rs"));
    settings.layout.workbench.agents_as = AgentsPlacement::EditorTabs;
    settings
}

/// Each split group has its own tab and … menu, and no agents column is drawn beside editor tabs.
pub(super) fn assert_split_tabs_draw(ids: &[String]) {
    assert!(
        has(ids, "editor-actions-2"),
        "the second group has its own … menu"
    );
    assert!(
        ids.iter().any(|id| id.starts_with("editor-tab:")),
        "the first group's tab"
    );
    assert!(
        ids.iter().any(|id| id.starts_with("editor-tab-2:")),
        "the second group's tab"
    );
    assert!(
        !ids.iter().any(|id| id.starts_with("agent-tab-")),
        "no agents column with editor tabs"
    );
}

/// Puts the agents back in a column beside the editor, after the sidebar.
pub(super) fn agents_column_comes_back(view: &Entity<Workspace>, cx: &mut VisualTestContext) {
    edit(view, cx, |settings| {
        let workbench = &mut settings.layout.workbench;
        workbench.agents_as = AgentsPlacement::Column;
        workbench.order.retain(|id| *id != RegionId::Sidebar);
        workbench.order.push(RegionId::Sidebar);
    });
    let ids = draw(view, 1280., cx);
    assert!(
        ids.iter()
            .any(|id| id.starts_with("agent-tab-") || id == "new-agent"),
        "the agents column is back"
    );
}

/// Chooses Workbench in the layout settings: its agents placement options are drawn.
pub(super) fn workbench_offers_its_agent_options(
    view: &Entity<Workspace>,
    cx: &mut VisualTestContext,
) {
    edit(view, cx, |settings| {
        settings.layout.kind = LayoutKind::Workbench
    });
    let ids = draw(view, 1280., cx);
    assert!(
        has(&ids, "agents-as-column") && has(&ids, "agents-as-editor-tabs"),
        "Workbench's options"
    );
}
