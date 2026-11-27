// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/23 21:12:55.596652
//+ Revised: 	2026/11/24 07:51:58.972924
// -----------------------------------------------------------------------------

//! The keys that move between the open tabs and close one: which tabs they act on, and when they
//! are left to what has the keyboard.

use super::{
    draw, edit,
    folder::{add_agent, edit_file, folder, keeps_edit, open_folder},
    open,
    steps::split_groups,
    workbench,
};
use crate::{keymap, shared::SharedAccess, terminal_panel::StartedShell, workspace::Workspace};
use gpui::{Entity, TestAppContext, VisualTestContext};
use orin_agents::AgentStatus;
use orin_settings::{AgentsPlacement, LayoutKind, Page, SettingsSection, WorkspaceSettings};
use orin_terminal::Session;
use std::path::PathBuf;
use tempfile::TempDir;

pub(super) const NEXT: &str = "next_tab";
pub(super) const PREVIOUS: &str = "previous_tab";
const CLOSE: &str = "close_tab";

/// Workbench with `a.rs`, `b.md` and `c.rs` open and `a.rs` shown.
pub(super) fn three_tabs() -> WorkspaceSettings {
    let mut settings = workbench();
    settings.layout.workbench.agents_as = AgentsPlacement::Column;
    settings.layout.workbench.groups.tabs[0] = ["a.rs", "b.md", "c.rs"].map(PathBuf::from).to_vec();
    settings.selected_file = Some(PathBuf::from("a.rs"));
    settings
}

/// `settings` in a drawn window with a folder open and Orin's shortcuts bound.
pub(super) fn with_tabs(
    settings: WorkspaceSettings,
    cx: &mut TestAppContext,
) -> (Entity<Workspace>, &mut VisualTestContext, [TempDir; 2]) {
    cx.update(|cx| keymap::apply(&Default::default(), cx));
    let (view, cx, store) = open(settings, cx);
    let files = folder();
    open_folder(&view, files.path(), cx);
    draw(&view, 1440., cx);
    (view, cx, [store, files])
}

/// Press `action`'s default key, in a window drawn as it is now.
pub(super) fn press(action: &str, view: &Entity<Workspace>, cx: &mut VisualTestContext) {
    draw(view, 1440., cx);
    let keys = keymap::shortcut(action).expect("the action").defaults();
    cx.simulate_keystrokes(&keys[0]);
}

fn shown(view: &Entity<Workspace>, group: usize, cx: &mut VisualTestContext) -> Option<PathBuf> {
    view.read_with(cx, |workspace, cx| {
        workspace.settings(cx).document_file(group).cloned()
    })
}

fn tabs(view: &Entity<Workspace>, group: usize, cx: &mut VisualTestContext) -> usize {
    view.read_with(cx, |workspace, cx| {
        workspace.settings(cx).layout.workbench.groups.tabs[group].len()
    })
}

fn file(name: &str) -> Option<PathBuf> {
    Some(PathBuf::from(name))
}

#[gpui::test]
fn component_keys_walk_the_tabs_and_round_the_ends(cx: &mut TestAppContext) {
    let (view, cx, _folders) = with_tabs(three_tabs(), cx);
    for expected in ["b.md", "c.rs", "a.rs"] {
        press(NEXT, &view, cx);
        assert_eq!(shown(&view, 0, cx), file(expected));
    }
    for expected in ["c.rs", "b.md"] {
        press(PREVIOUS, &view, cx);
        assert_eq!(shown(&view, 0, cx), file(expected));
    }
    assert_eq!(tabs(&view, 0, cx), 3, "none opened or closed");
}

#[gpui::test]
fn component_a_key_closes_the_shown_tab(cx: &mut TestAppContext) {
    let (view, cx, _folders) = with_tabs(three_tabs(), cx);
    press(CLOSE, &view, cx);
    assert_eq!((tabs(&view, 0, cx), shown(&view, 0, cx)), (2, file("b.md")));
    press(CLOSE, &view, cx);
    press(CLOSE, &view, cx);
    assert_eq!((tabs(&view, 0, cx), shown(&view, 0, cx)), (0, None));
    press(CLOSE, &view, cx);
    press(NEXT, &view, cx);
    assert_eq!(shown(&view, 0, cx), None, "nothing left to act on");
}

#[gpui::test]
fn component_unsaved_edits_keep_their_tab(cx: &mut TestAppContext) {
    let (view, cx, _folders) = with_tabs(three_tabs(), cx);
    edit_file(&view, 0, cx);
    for action in [CLOSE, NEXT, PREVIOUS] {
        view.update(cx, |workspace, cx| workspace.clear_error(cx));
        press(action, &view, cx);
        assert_eq!(shown(&view, 0, cx), file("a.rs"), "{action}");
        assert!(keeps_edit(&view, 0, cx), "{action}");
        view.read_with(cx, |workspace, cx| {
            assert!(workspace.error(cx).is_some(), "{action} says why")
        });
    }
    assert_eq!(tabs(&view, 0, cx), 3);
}

#[gpui::test]
fn component_keys_act_on_the_group_in_use(cx: &mut TestAppContext) {
    let mut settings = split_groups();
    settings.layout.workbench.agents_as = AgentsPlacement::Column;
    settings.layout.workbench.groups.tabs[1].push(PathBuf::from("c.rs"));
    settings.layout.workbench.groups.focused = 1;
    let (view, cx, _folders) = with_tabs(settings, cx);
    press(NEXT, &view, cx);
    assert_eq!(shown(&view, 1, cx), file("c.rs"));
    press(CLOSE, &view, cx);
    assert_eq!((tabs(&view, 1, cx), shown(&view, 1, cx)), (1, file("b.md")));
    assert_eq!(shown(&view, 0, cx), file("a.rs"), "the other is left alone");
}

#[gpui::test]
fn component_keys_act_in_the_documents_region_while_it_is_shown(cx: &mut TestAppContext) {
    let mut settings = three_tabs();
    settings.layout.kind = LayoutKind::Supervisor;
    let (view, cx, _folders) = with_tabs(settings, cx);
    press(NEXT, &view, cx);
    assert_eq!(shown(&view, 0, cx), file("b.md"));
    edit(&view, cx, |settings| {
        settings.layout.supervisor.pane.documents.visible = false
    });
    press(NEXT, &view, cx);
    press(CLOSE, &view, cx);
    assert_eq!(shown(&view, 0, cx), file("b.md"), "out of sight");
    assert_eq!(tabs(&view, 0, cx), 3);
}

#[gpui::test]
fn component_a_page_over_the_tabs_leaves_them_alone(cx: &mut TestAppContext) {
    let (view, cx, _folders) = with_tabs(three_tabs(), cx);
    edit(&view, cx, |settings| {
        settings.page = Some(Page::Settings(SettingsSection::Keyboard))
    });
    press(NEXT, &view, cx);
    press(CLOSE, &view, cx);
    assert_eq!((tabs(&view, 0, cx), shown(&view, 0, cx)), (3, file("a.rs")));
}

#[gpui::test]
fn component_conversation_tabs_are_among_them(cx: &mut TestAppContext) {
    let mut settings = three_tabs();
    settings.layout.workbench.agents_as = AgentsPlacement::EditorTabs;
    let (view, cx, _folders) = with_tabs(settings, cx);
    add_agent(&view, AgentStatus::Ready, cx);
    let showing = |cx: &mut VisualTestContext| {
        view.read_with(cx, |workspace, _| workspace.conversation_tabs.showing)
    };
    assert!(showing(cx), "a new agent's conversation is shown");
    press(NEXT, &view, cx);
    assert!(!showing(cx), "round to the first file");
    assert_eq!(shown(&view, 0, cx), file("a.rs"));
    press(PREVIOUS, &view, cx);
    assert!(showing(cx), "and back");
    // Away from its message box, which would keep the key.
    cx.update(|window, cx| window.focus(&view.read(cx).focus.clone()));
    press(CLOSE, &view, cx);
    view.read_with(cx, |workspace, cx| {
        assert!(workspace.conversation_tabs.open.is_empty());
        let agents = workspace.agent_list.read(cx).agents.len();
        assert_eq!(agents, 1, "the agent keeps running");
    });
    assert_eq!(tabs(&view, 0, cx), 3);
}

#[gpui::test]
fn component_an_agents_message_box_keeps_the_closing_key(cx: &mut TestAppContext) {
    let (view, cx, _folders) = with_tabs(three_tabs(), cx);
    add_agent(&view, AgentStatus::Ready, cx);
    draw(&view, 1440., cx);
    cx.update(|window, cx| {
        view.update(cx, |workspace, cx| {
            workspace.agent_list.read(cx).focus_selected(window, cx)
        })
    });
    press(CLOSE, &view, cx);
    assert_eq!(tabs(&view, 0, cx), 3, "left to the message box");
    press(NEXT, &view, cx);
    assert_eq!(shown(&view, 0, cx), file("b.md"), "the others still work");
}

#[gpui::test]
fn component_the_shell_keeps_the_closing_key(cx: &mut TestAppContext) {
    let (view, cx, folders) = with_tabs(three_tabs(), cx);
    edit(&view, cx, |settings| settings.layout.terminal_open = true);
    let result = Session::spawn_shell(folders[1].path(), 24, 80);
    cx.update(|window, cx| {
        view.update(cx, |workspace, cx| {
            let generation = workspace.project_model.read(cx).generation;
            let started = StartedShell { generation, result };
            let terminal = workspace.terminal.clone();
            terminal.update(cx, |terminal, cx| {
                terminal.shell_ready(started, window, cx);
                terminal.focus(window, cx);
            });
        })
    });
    press(CLOSE, &view, cx);
    assert_eq!(tabs(&view, 0, cx), 3, "left to the shell");
    press(NEXT, &view, cx);
    assert_eq!(shown(&view, 0, cx), file("b.md"), "the others still work");
    let session = view.update(cx, |workspace, cx| {
        workspace
            .terminal
            .update(cx, |terminal, _| terminal.detach())
    });
    let session = session.expect("the shell's session");
    let stopped = session.lock().expect("the session").stop();
    assert!(stopped.is_ok(), "{stopped:?}");
}
