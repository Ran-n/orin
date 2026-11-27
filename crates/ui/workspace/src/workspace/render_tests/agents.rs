// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/23 17:22:28.197977
//+ Revised: 	2026/11/24 07:51:54.464030
// -----------------------------------------------------------------------------

//! Choosing an agent: the shortcuts and the rows show its conversation where the layout does.

use super::{
    draw, edit,
    folder::{add_agent, edit_file, folder, open_folder},
    open, workbench,
};
use crate::{NextAgentNeedingYou, SelectAgent1, shared::SharedAccess, workspace::Workspace};
use gpui::{Entity, Modifiers, MouseButton, TestAppContext, VisualTestContext, point, px};
use orin_agents::AgentStatus;
use orin_settings::{
    AgentsPlacement, LayoutKind, Page, SettingsSection, SidebarView, WorkspaceSettings,
};
use std::path::PathBuf;

/// Workbench with conversations as editor tabs beside `a.rs`, and the agents in the sidebar.
fn editor_tabs() -> WorkspaceSettings {
    let mut settings = workbench();
    settings.layout.workbench.agents_as = AgentsPlacement::EditorTabs;
    settings.layout.workbench.view = SidebarView::Agents;
    settings.layout.workbench.groups.tabs[0] = vec![PathBuf::from("a.rs"), PathBuf::from("c.rs")];
    settings.selected_file = Some(PathBuf::from("a.rs"));
    settings
}

fn showing(view: &Entity<Workspace>, cx: &mut VisualTestContext) -> bool {
    view.read_with(cx, |workspace, _| workspace.conversation_tabs.showing)
}

fn conversation_tabs(view: &Entity<Workspace>, cx: &mut VisualTestContext) -> usize {
    view.read_with(cx, |workspace, _| workspace.conversation_tabs.open.len())
}

#[gpui::test]
fn regression_a_file_that_was_refused_leaves_the_conversation_shown(cx: &mut TestAppContext) {
    let (view, cx, _store) = open(editor_tabs(), cx);
    let files = folder();
    open_folder(&view, files.path(), cx);
    add_agent(&view, AgentStatus::Ready, cx);
    assert!(showing(&view, cx), "a new agent's conversation is shown");
    edit_file(&view, 0, cx);
    view.update(cx, |workspace, cx| {
        workspace.select_file(PathBuf::from("c.rs"), cx)
    });
    assert!(showing(&view, cx), "refused: nothing opened");
    view.update(cx, |workspace, cx| {
        workspace.select_file(PathBuf::from("a.rs"), cx)
    });
    assert!(!showing(&view, cx), "the file behind it is asked for");
}

#[gpui::test]
fn regression_a_press_on_the_agents_row_opens_its_closed_tab(cx: &mut TestAppContext) {
    let (view, cx, _store) = open(editor_tabs(), cx);
    let files = folder();
    open_folder(&view, files.path(), cx);
    add_agent(&view, AgentStatus::Ready, cx);
    view.update(cx, |workspace, _| workspace.conversation_tabs.open.clear());
    draw(&view, 1440., cx);
    let row = view.read_with(cx, |workspace, _| {
        workspace.controls.borrow()["agent-session-0"].clone()
    });
    let press = point(px(row.x + 20.), px(row.y + row.height / 2.));
    cx.simulate_mouse_down(press, MouseButton::Left, Modifiers::none());
    draw(&view, 1440., cx);
    assert_eq!(conversation_tabs(&view, cx), 1);
    assert!(showing(&view, cx));
}

#[gpui::test]
fn component_closing_a_conversation_with_the_keyboard_in_it_keeps_it_closed(
    cx: &mut TestAppContext,
) {
    let (view, cx, _store) = open(editor_tabs(), cx);
    let files = folder();
    open_folder(&view, files.path(), cx);
    add_agent(&view, AgentStatus::Ready, cx);
    cx.update(|window, cx| view.read(cx).agent_list.read(cx).focus_selected(window, cx));
    draw(&view, 1440., cx);
    draw(&view, 1440., cx);
    view.update(cx, |workspace, _| workspace.conversation_tabs.open.clear());
    draw(&view, 1440., cx);
    assert_eq!(conversation_tabs(&view, cx), 0);
    cx.update(|window, cx| {
        let focus = view.read(cx).focus.clone();
        assert_eq!(
            window.focused(cx),
            Some(focus),
            "the window has the keyboard"
        );
    });
}

#[gpui::test]
fn regression_turning_editor_tabs_on_opens_the_selected_agents(cx: &mut TestAppContext) {
    let mut settings = editor_tabs();
    settings.layout.workbench.agents_as = AgentsPlacement::Column;
    let (view, cx, _store) = open(settings, cx);
    let files = folder();
    open_folder(&view, files.path(), cx);
    add_agent(&view, AgentStatus::Ready, cx);
    assert_eq!(conversation_tabs(&view, cx), 0, "the column shows it");
    edit(&view, cx, |settings| {
        settings.layout.workbench.agents_as = AgentsPlacement::EditorTabs
    });
    cx.run_until_parked();
    assert_eq!(conversation_tabs(&view, cx), 1);
    assert!(showing(&view, cx));
}

#[gpui::test]
fn regression_agent_shortcuts_show_the_conversation_wherever_it_is(cx: &mut TestAppContext) {
    let (view, cx, _store) = open(editor_tabs(), cx);
    let files = folder();
    open_folder(&view, files.path(), cx);
    add_agent(&view, AgentStatus::WaitingPermission, cx);
    let hide = |cx: &mut VisualTestContext| {
        edit(&view, cx, |settings| {
            settings.page = Some(Page::Settings(SettingsSection::Layout))
        });
        view.update(cx, |workspace, _| {
            workspace.conversation_tabs.showing = false
        });
        draw(&view, 1440., cx);
    };
    let shown = |cx: &mut VisualTestContext| {
        view.read_with(cx, |workspace, cx| {
            workspace.settings(cx).page.is_none() && workspace.conversation_tabs.showing
        })
    };
    hide(cx);
    cx.dispatch_action(SelectAgent1);
    assert!(shown(cx), "Ctrl+1");
    hide(cx);
    cx.dispatch_action(NextAgentNeedingYou);
    assert!(shown(cx), "Ctrl+J");
    edit(&view, cx, |settings| {
        settings.layout.kind = LayoutKind::MissionControl;
        settings.layout.mission.showing_agent = false;
    });
    draw(&view, 1440., cx);
    cx.dispatch_action(NextAgentNeedingYou);
    view.read_with(cx, |workspace, cx| {
        assert!(
            workspace.settings(cx).layout.mission.showing_agent,
            "its tab"
        );
    });
}

#[gpui::test]
fn component_an_agent_shortcut_with_no_such_agent_leaves_the_page(cx: &mut TestAppContext) {
    let (view, cx, _store) = open(editor_tabs(), cx);
    let files = folder();
    open_folder(&view, files.path(), cx);
    let page = Some(Page::Settings(SettingsSection::Layout));
    edit(&view, cx, |settings| settings.page = page);
    draw(&view, 1440., cx);
    cx.dispatch_action(SelectAgent1);
    cx.dispatch_action(NextAgentNeedingYou);
    view.read_with(cx, |workspace, cx| {
        assert_eq!(workspace.settings(cx).page, page)
    });
}
