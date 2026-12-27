/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 04:12:08.255009
+ Revised: 	2026/12/27 04:12:08.255009
*/

//! Mentioning the open file in the agent's message: the chip follows the editor's document and
//! selection, Alt+K in a document puts `@a.rs#5-10 ` in the message box and moves the keyboard
//! there, and a Files row's right-click menu mentions the file; with no agent, neither does
//! anything but say "Start an agent first".

use super::{
    draw,
    folder::{add_agent, folder, open_folder, show_file},
    open, workbench,
};
use crate::{
    keymap,
    menus::{Menu, MenuPress},
    shared::SharedAccess,
    shell_data::OpenDocument,
    texts::menus::start_an_agent_first,
    workspace::Workspace,
};
use gpui::{Entity, Modifiers, TestAppContext, VisualTestContext, point, px};
use orin_agents::AgentStatus;
use std::{fs, path::PathBuf};
use tempfile::TempDir;

/// Twelve lines, "line 1" to "line 12".
fn twelve_lines() -> String {
    (1..=12).map(|line| format!("line {line}\n")).collect()
}

/// Workbench with Orin's keys bound, `a.rs` (twelve lines) open in the editor, and lines 5–10
/// selected there with the keyboard in it.
fn document_open(cx: &mut TestAppContext) -> (Entity<Workspace>, &mut VisualTestContext, TempDir) {
    cx.update(|cx| keymap::apply(&Default::default(), cx));
    let mut settings = workbench();
    settings.selected_file = Some(PathBuf::from("a.rs"));
    let (view, cx, _store) = open(settings, cx);
    let files = folder();
    fs::write(files.path().join("a.rs"), twelve_lines()).expect("a.rs");
    open_folder(&view, files.path(), cx);
    show_file(&view, 0, cx);
    let text = twelve_lines();
    let selection = text.find("line 5").unwrap()..text.find("line 11").unwrap();
    let editor = view.read_with(cx, |workspace, cx| {
        workspace
            .code_view_for(0)
            .read(cx)
            .editor
            .clone()
            .expect("the editor")
    });
    editor.update(cx, |editor, cx| {
        editor.buffer_mut().set_selection(selection).unwrap();
        cx.notify();
    });
    cx.update(|window, cx| window.focus(&editor.read(cx).focus));
    draw(&view, 1440., cx);
    (view, cx, files)
}

fn draft(view: &Entity<Workspace>, cx: &mut VisualTestContext) -> String {
    view.read_with(cx, |workspace, cx| {
        let list = workspace.agent_list.read(cx);
        let composer = &list.agents[0].view.read(cx).composer;
        composer.read(cx).buffer().text().to_owned()
    })
}

fn composer_focused(view: &Entity<Workspace>, cx: &mut VisualTestContext) -> bool {
    cx.update(|window, cx| {
        let list = view.read(cx).agent_list.read(cx);
        let composer = &list.agents[0].view.read(cx).composer;
        composer.read(cx).focus.is_focused(window)
    })
}

#[gpui::test]
fn component_the_chip_follows_the_editors_document_and_selection(cx: &mut TestAppContext) {
    let (view, cx, _files) = document_open(cx);
    add_agent(&view, AgentStatus::Ready, cx);
    let document = view.read_with(cx, |workspace, cx| {
        let list = workspace.agent_list.read(cx);
        list.agents[0].view.read(cx).context.document.clone()
    });
    let selected: String = (5..=10).map(|line| format!("line {line}\n")).collect();
    assert_eq!(
        document,
        Some(OpenDocument {
            path: PathBuf::from("a.rs"),
            lines: Some((5, 10)),
            selected: Some(selected),
        })
    );
}

#[gpui::test]
fn component_alt_k_in_a_document_mentions_its_selected_lines(cx: &mut TestAppContext) {
    let (view, cx, _files) = document_open(cx);
    add_agent(&view, AgentStatus::Ready, cx);
    draw(&view, 1440., cx);
    cx.simulate_keystrokes("alt-k");
    draw(&view, 1440., cx);
    assert_eq!(draft(&view, cx), "@a.rs#5-10 ");
    assert!(
        composer_focused(&view, cx),
        "the keyboard is in the message box"
    );
}

#[gpui::test]
fn component_alt_k_with_no_agent_only_says_to_start_one(cx: &mut TestAppContext) {
    let (view, cx, _files) = document_open(cx);
    cx.simulate_keystrokes("alt-k");
    view.read_with(cx, |workspace, cx| {
        assert_eq!(workspace.error(cx), Some(start_an_agent_first()));
        assert!(workspace.agent_list.read(cx).agents.is_empty());
    });
}

/// Open the Files row menu for `a.rs`, unless it is open, and draw it.
fn open_row_menu(view: &Entity<Workspace>, cx: &mut VisualTestContext) {
    cx.update(|window, cx| {
        view.update(cx, |workspace, cx| {
            if workspace.menu.open.is_some() {
                return;
            }
            let menu = Menu::FileRow {
                path: PathBuf::from("a.rs"),
            };
            workspace.toggle_menu(MenuPress::new(menu, "file:a.rs"), window, cx);
        })
    });
    draw(view, 1440., cx);
}

#[gpui::test]
fn component_a_files_rows_menu_mentions_the_file(cx: &mut TestAppContext) {
    let (view, cx, _files) = document_open(cx);
    open_row_menu(&view, cx);
    let entry = view.read_with(cx, |workspace, _| {
        workspace.controls.borrow()["file-mention"].clone()
    });
    assert!(!entry.enabled, "greyed with no agent");
    add_agent(&view, AgentStatus::Ready, cx);
    open_row_menu(&view, cx);
    let entry = view.read_with(cx, |workspace, _| {
        workspace.controls.borrow()["file-mention"].clone()
    });
    assert!(entry.enabled);
    let middle = point(
        px(entry.x + entry.width / 2.),
        px(entry.y + entry.height / 2.),
    );
    cx.simulate_click(middle, Modifiers::none());
    draw(&view, 1440., cx);
    assert_eq!(draft(&view, cx), "@a.rs ", "no lines from a menu");
    assert!(composer_focused(&view, cx));
}
