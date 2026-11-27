// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 17:28:12.632277
//+ Revised: 	2026/11/18 13:04:37.721392
// -----------------------------------------------------------------------------

//! Mission control drawn headlessly: the tab strip, All agents with its invitation while no agent
//! runs, the review beside the grid on request, the title bar without an agents toggle, and the
//! third card in Settings › Layout.

use super::{draw, edit, has, open};
use crate::{regions::strategy, shared::SharedAccess, workspace::Workspace};
use gpui::{Entity, TestAppContext, VisualTestContext};
use orin_settings::{LayoutKind, Page, ReviewTab, SettingsSection, WorkspaceSettings};

fn mission() -> WorkspaceSettings {
    let mut settings = WorkspaceSettings::default();
    settings.layout.kind = LayoutKind::MissionControl;
    settings.layout.terminal_open = false;
    settings
}

#[gpui::test]
fn component_mission_control_draws_its_tabs_and_the_grid(cx: &mut TestAppContext) {
    let (view, cx, _folder) = open(mission(), cx);
    let ids = draw(&view, 1280., cx);
    for id in [
        "mission-tab-all",
        "mission-new-agent",
        "region-tiles",
        "toggle-review",
    ] {
        assert!(has(&ids, id), "{id} is drawn");
    }
    assert!(!has(&ids, "toggle-agents"), "no agents list to toggle");
    assert!(
        !has(&ids, "region-review"),
        "the grid has the width to itself"
    );
    toggle_agents_changes_nothing(&view, cx);
}

/// Ctrl+B does nothing in Mission control: there is no agents list to hide.
fn toggle_agents_changes_nothing(view: &Entity<Workspace>, cx: &mut VisualTestContext) {
    cx.update(|window, cx| view.update(cx, |workspace, cx| workspace.toggle_agents(window, cx)));
    view.read_with(cx, |workspace, cx| {
        assert_eq!(
            workspace.settings(cx).layout.mission,
            mission().layout.mission,
            "Ctrl+B changes nothing"
        )
    });
}

#[gpui::test]
fn component_files_open_beside_the_grid_and_an_agentless_tab_falls_back(cx: &mut TestAppContext) {
    let (view, cx, _folder) = open(mission(), cx);
    view.update(cx, |workspace, cx| {
        strategy(LayoutKind::MissionControl).show_review(workspace, ReviewTab::Files, cx)
    });
    let ids = draw(&view, 1000., cx);
    assert!(
        has(&ids, "region-tiles") && has(&ids, "region-review"),
        "Files beside the grid"
    );
    agentless_tab_falls_back(&view, cx);
}

/// A tab on no agent shows All agents instead, and the review stays open beside the grid.
fn agentless_tab_falls_back(view: &Entity<Workspace>, cx: &mut VisualTestContext) {
    edit(view, cx, |settings| {
        settings.layout.mission.showing_agent = true
    });
    view.update(cx, |workspace, cx| workspace.follow_mission_tabs(cx));
    view.read_with(cx, |workspace, cx| {
        assert!(
            !workspace.settings(cx).layout.mission.showing_agent,
            "no agent, so All agents"
        );
        assert!(workspace.settings(cx).layout.mission.grid_review.is_shown());
    });
}

#[gpui::test]
fn component_the_third_card_chooses_mission_control(cx: &mut TestAppContext) {
    let settings = WorkspaceSettings {
        page: Some(Page::Settings(SettingsSection::Layout)),
        ..WorkspaceSettings::default()
    };
    let (view, cx, _folder) = open(settings, cx);
    let ids = draw(&view, 1280., cx);
    assert!(has(&ids, "layout-mission"), "a card for Mission control");
    view.update(cx, |workspace, cx| {
        workspace.settings_page.update(cx, |page, cx| {
            page.choose_layout(LayoutKind::MissionControl, cx)
        })
    });
    view.read_with(cx, |workspace, cx| {
        assert_eq!(
            workspace.settings(cx).layout.kind,
            LayoutKind::MissionControl
        )
    });
}
