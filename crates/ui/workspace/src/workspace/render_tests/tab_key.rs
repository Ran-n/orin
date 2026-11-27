// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/23 18:48:24.047498
//+ Revised: 	2026/11/26 07:06:48.518615
// -----------------------------------------------------------------------------

//! The Tab key: it walks the window's controls, pressing them with Enter, and stays the text's own
//! in the code editor and the shell's own in the terminal.

use super::{
    draw, edit,
    folder::{edit_file, folder, open_folder},
    open, workbench,
};
use crate::{menus::Menu, terminal_panel::StartedShell, workspace::Workspace};
use gpui::{Entity, FocusHandle, TestAppContext, VisualTestContext, px, size};
use orin_settings::{Page, RegionId, SidebarView, WorkspaceSettings};
use orin_terminal::Session;
use std::path::PathBuf;

fn focused(cx: &mut VisualTestContext) -> Option<FocusHandle> {
    cx.update(|window, cx| window.focused(cx))
}

fn file_open() -> WorkspaceSettings {
    let mut settings = workbench();
    settings.layout.workbench.groups.tabs[0] = vec![PathBuf::from("a.rs")];
    settings.selected_file = Some(PathBuf::from("a.rs"));
    settings
}

fn window_focus(view: &Entity<Workspace>, cx: &mut VisualTestContext) -> FocusHandle {
    view.read_with(cx, |workspace, _| workspace.focus.clone())
}

#[gpui::test]
fn regression_tab_walks_the_windows_controls(cx: &mut TestAppContext) {
    let (view, cx, _store) = open(file_open(), cx);
    draw(&view, 1440., cx);
    let window_focus = window_focus(&view, cx);
    let mut seen = vec![window_focus];
    for _ in 0..6 {
        cx.simulate_keystrokes("tab");
        draw(&view, 1440., cx);
        let now = focused(cx).expect("a control has the keyboard");
        assert!(!seen.contains(&now), "each Tab reaches another control");
        seen.push(now);
    }
    cx.simulate_keystrokes("shift-tab");
    assert_eq!(focused(cx).as_ref(), seen.get(5), "and Shift+Tab goes back");
}

#[gpui::test]
fn regression_a_control_reached_with_tab_is_pressed_with_enter(cx: &mut TestAppContext) {
    let mut settings = workbench();
    // Its header has one control: the region's … menu.
    settings.layout.workbench.view = SidebarView::SourceControl;
    let (view, cx, _store) = open(settings, cx);
    draw(&view, 1440., cx);
    cx.simulate_keystrokes("tab enter");
    view.read_with(cx, |workspace, _| {
        let open = workspace.menu.open.as_ref().map(|open| open.menu.clone());
        assert_eq!(open, Some(Menu::Region(RegionId::Sidebar)));
    });
}

#[gpui::test]
fn regression_tab_scrolls_welcome_and_it_opens_at_its_top_again(cx: &mut TestAppContext) {
    let settings = WorkspaceSettings {
        page: Some(Page::Welcome),
        recent_projects: (0..6)
            .map(|folder| std::env::temp_dir().join(format!("project-{folder}")))
            .collect(),
        ..WorkspaceSettings::default()
    };
    let (view, cx, _store) = open(settings, cx);
    cx.simulate_resize(size(px(1000.), px(300.)));
    cx.run_until_parked();
    let offset = |cx: &mut VisualTestContext| {
        view.read_with(cx, |workspace, _| workspace.page_scrolls.welcome.offset().y)
    };
    assert_eq!(offset(cx), px(0.));
    let mut reached = px(0.);
    for _ in 0..24 {
        cx.simulate_keystrokes("tab");
        cx.run_until_parked();
        reached = reached.min(offset(cx));
    }
    assert!(reached < px(0.), "the page follows the keyboard");
    cx.update(|window, cx| view.update(cx, |workspace, cx| workspace.show_welcome(window, cx)));
    assert_eq!(offset(cx), px(0.));
}

#[gpui::test]
fn component_tab_in_the_code_editor_stays_in_the_text(cx: &mut TestAppContext) {
    let (view, cx, _store) = open(file_open(), cx);
    let files = folder();
    open_folder(&view, files.path(), cx);
    edit_file(&view, 0, cx);
    let editor = view.read_with(cx, |workspace, cx| {
        workspace.code_view.read(cx).editor.clone()
    });
    let editor = editor.expect("the editor");
    let focus = editor.read_with(cx, |editor, _| editor.focus.clone());
    cx.update(|window, _| window.focus(&focus));
    draw(&view, 1440., cx);
    let text = |cx: &mut VisualTestContext| {
        editor.read_with(cx, |editor, _| editor.buffer().text().to_owned())
    };
    let before = text(cx);
    cx.simulate_keystrokes("tab");
    assert_ne!(text(cx), before, "Tab indents");
    cx.simulate_keystrokes("shift-tab");
    assert_eq!(focused(cx), Some(focus), "and neither leaves the editor");
}

#[gpui::test]
fn component_tab_in_the_terminal_goes_to_the_shell(cx: &mut TestAppContext) {
    let (view, cx, _store) = open(workbench(), cx);
    let files = folder();
    open_folder(&view, files.path(), cx);
    edit(&view, cx, |settings| settings.layout.terminal_open = true);
    let result = Session::spawn_shell(files.path(), 24, 80);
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
    draw(&view, 1440., cx);
    let shell = focused(cx).expect("the shell has the keyboard");
    assert_ne!(shell, window_focus(&view, cx));
    cx.simulate_keystrokes("tab");
    cx.simulate_keystrokes("shift-tab");
    assert_eq!(focused(cx), Some(shell), "neither leaves the terminal");
    let session = view.update(cx, |workspace, cx| {
        workspace
            .terminal
            .update(cx, |terminal, _| terminal.detach())
    });
    let session = session.expect("the shell's session");
    let stopped = session.lock().expect("the session").stop();
    assert!(stopped.is_ok(), "{stopped:?}");
}
