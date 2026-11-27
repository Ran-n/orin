// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/25 16:26:14.740635
//+ Revised: 	2026/11/25 19:51:12.612260
// -----------------------------------------------------------------------------

//! Choosing an agent shows its conversation even where the layout had hidden it: wide review over
//! the conversation, or Workbench's agents column out of sight.

use super::{
    draw, edit,
    folder::{add_agent, folder, open_folder},
    has, open, workbench,
};
use crate::{NextAgentNeedingYou, shared::SharedAccess, workspace::Workspace};
use gpui::{Entity, Modifiers, MouseButton, TestAppContext, VisualTestContext, point, px};
use orin_agents::AgentStatus;
use orin_settings::{AgentsPlacement, LayoutKind, SidebarView, WorkspaceSettings};
use tempfile::TempDir;

/// A window with `settings`, a folder open and an agent that needs an answer.
fn waiting_agent(
    settings: WorkspaceSettings,
    cx: &mut TestAppContext,
) -> (Entity<Workspace>, &mut VisualTestContext, [TempDir; 2]) {
    let (view, cx, store) = open(settings, cx);
    let files = folder();
    open_folder(&view, files.path(), cx);
    add_agent(&view, AgentStatus::WaitingPermission, cx);
    (view, cx, [store, files])
}

/// Whether the keyboard is in the agent's message box, as drawn.
fn composing(view: &Entity<Workspace>, cx: &mut VisualTestContext) -> bool {
    cx.update(|window, cx| {
        let list = view.read(cx).agent_list.read(cx);
        let composer = list.agents[0].view.read(cx).composer.clone();
        composer.read(cx).focus.is_focused(window)
    })
}

/// Workbench with the agents listed in the sidebar, and their column hidden.
fn hidden_column(
    cx: &mut TestAppContext,
) -> (Entity<Workspace>, &mut VisualTestContext, [TempDir; 2]) {
    let mut settings = workbench();
    settings.layout.workbench.agents_as = AgentsPlacement::Column;
    settings.layout.workbench.view = SidebarView::Agents;
    settings.layout.workbench.sidebar.visible = true;
    let (view, cx, folders) = waiting_agent(settings, cx);
    edit(&view, cx, |settings| {
        settings.layout.workbench.agents.visible = false
    });
    assert!(!has(&draw(&view, 1440., cx), "region-agents"));
    (view, cx, folders)
}

#[gpui::test]
fn regression_an_agent_key_ends_wide_review(cx: &mut TestAppContext) {
    // The agent was selected behind the review, and typing went nowhere.
    let (view, cx, _folders) = waiting_agent(WorkspaceSettings::default(), cx);
    edit(&view, cx, |settings| {
        settings.layout.supervisor.pane.review_wide = true
    });
    assert!(!has(&draw(&view, 1440., cx), "region-conversation"));
    cx.dispatch_action(NextAgentNeedingYou);
    assert!(has(&draw(&view, 1440., cx), "region-conversation"));
    draw(&view, 1440., cx);
    assert!(composing(&view, cx));
}

#[gpui::test]
fn regression_an_agent_key_ends_mission_controls_wide_review(cx: &mut TestAppContext) {
    let mut settings = WorkspaceSettings::default();
    settings.layout.kind = LayoutKind::MissionControl;
    let (view, cx, _folders) = waiting_agent(settings, cx);
    edit(&view, cx, |settings| {
        settings.layout.mission.showing_agent = true;
        let pane = settings.layout.review_pane_mut();
        pane.expect("Mission control has a review").review_wide = true;
    });
    assert!(!has(&draw(&view, 1440., cx), "region-conversation"));
    cx.dispatch_action(NextAgentNeedingYou);
    assert!(has(&draw(&view, 1440., cx), "region-conversation"));
}

#[gpui::test]
fn regression_an_agent_key_shows_the_hidden_agents_column(cx: &mut TestAppContext) {
    let (view, cx, _folders) = hidden_column(cx);
    cx.dispatch_action(NextAgentNeedingYou);
    assert!(has(&draw(&view, 1440., cx), "region-agents"));
    draw(&view, 1440., cx);
    assert!(composing(&view, cx));
}

#[gpui::test]
fn regression_a_press_on_an_agents_row_shows_the_hidden_column(cx: &mut TestAppContext) {
    let (view, cx, _folders) = hidden_column(cx);
    let row = view.read_with(cx, |workspace, _| {
        workspace.controls.borrow()["agent-session-0"].clone()
    });
    let press = point(px(row.x + 20.), px(row.y + row.height / 2.));
    cx.simulate_mouse_down(press, MouseButton::Left, Modifiers::none());
    draw(&view, 1440., cx);
    cx.run_until_parked();
    assert!(has(&draw(&view, 1440., cx), "region-agents"));
    view.read_with(cx, |workspace, cx| {
        assert!(workspace.settings(cx).layout.workbench.agents.visible);
    });
}
