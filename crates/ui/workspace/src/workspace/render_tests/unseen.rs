// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/25 16:26:14.812955
//+ Revised: 	2026/11/25 19:51:12.778182
// -----------------------------------------------------------------------------

//! Keys that act on the open file leave it alone while something else has its place or the
//! keyboard: a page, a conversation, or the shell, which pastes with the preview's key.

use super::{
    draw, edit,
    folder::add_agent,
    tab_keys::{press, three_tabs, with_tabs},
};
use crate::{shared::SharedAccess, terminal_panel::StartedShell, workspace::Workspace};
use gpui::{ClipboardItem, Entity, TestAppContext, VisualTestContext};
use orin_agents::AgentStatus;
use orin_settings::{AgentsPlacement, Page, SettingsSection, SplitDirection, WorkspaceSettings};
use orin_terminal::Session;
use std::path::{Path, PathBuf};

const SPLIT: &str = "split_editor_right";
const PREVIEW: &str = "toggle_markdown_preview";

fn split(view: &Entity<Workspace>, cx: &mut VisualTestContext) -> Option<SplitDirection> {
    view.read_with(cx, |workspace, cx| {
        workspace.settings(cx).layout.workbench.groups.split
    })
}

fn previewing(view: &Entity<Workspace>, cx: &mut VisualTestContext) -> bool {
    view.read_with(cx, |workspace, cx| workspace.settings(cx).markdown_preview)
}

/// `b.md` shown among the tabs, as its source.
fn markdown_open() -> WorkspaceSettings {
    WorkspaceSettings {
        selected_file: Some(PathBuf::from("b.md")),
        markdown_preview: false,
        ..three_tabs()
    }
}

/// Give the window a shell in `folder`, with the keyboard.
fn shell(view: &Entity<Workspace>, folder: &Path, cx: &mut VisualTestContext) {
    edit(view, cx, |settings| settings.layout.terminal_open = true);
    let result = Session::spawn_shell(folder, 24, 80);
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
    draw(view, 1440., cx);
}

fn waiting_for_the_shell(view: &Entity<Workspace>, cx: &mut VisualTestContext) -> bool {
    view.read_with(cx, |workspace, cx| {
        workspace.terminal.read(cx).catching_up(cx)
    })
}

fn stop_shell(view: &Entity<Workspace>, cx: &mut VisualTestContext) {
    let session = view.update(cx, |workspace, cx| {
        let terminal = workspace.terminal.clone();
        terminal.update(cx, |terminal, _| terminal.detach())
    });
    let session = session.expect("the shell's session");
    let stopped = session.lock().expect("the session").stop();
    assert!(stopped.is_ok(), "{stopped:?}");
}

#[gpui::test]
fn component_the_split_key_splits_the_editor_on_screen(cx: &mut TestAppContext) {
    let (view, cx, _folders) = with_tabs(three_tabs(), cx);
    press(SPLIT, &view, cx);
    assert_eq!(split(&view, cx), Some(SplitDirection::Right));
}

#[gpui::test]
fn regression_the_split_key_leaves_an_editor_behind_a_page_alone(cx: &mut TestAppContext) {
    let (view, cx, _folders) = with_tabs(three_tabs(), cx);
    edit(&view, cx, |settings| {
        settings.page = Some(Page::Settings(SettingsSection::Layout))
    });
    press(SPLIT, &view, cx);
    assert_eq!(split(&view, cx), None, "nothing changes out of sight");
}

#[gpui::test]
fn regression_the_split_key_leaves_a_file_behind_a_conversation_alone(cx: &mut TestAppContext) {
    let mut settings = three_tabs();
    settings.layout.workbench.agents_as = AgentsPlacement::EditorTabs;
    let (view, cx, _folders) = with_tabs(settings, cx);
    add_agent(&view, AgentStatus::Ready, cx);
    press(SPLIT, &view, cx);
    assert_eq!(
        split(&view, cx),
        None,
        "the menu isn't offered there either"
    );
}

#[gpui::test]
fn component_the_preview_key_previews_the_file_on_screen(cx: &mut TestAppContext) {
    let (view, cx, _folders) = with_tabs(markdown_open(), cx);
    press(PREVIEW, &view, cx);
    assert!(previewing(&view, cx));
}

#[gpui::test]
fn regression_the_preview_key_leaves_a_file_behind_a_page_alone(cx: &mut TestAppContext) {
    let (view, cx, _folders) = with_tabs(markdown_open(), cx);
    edit(&view, cx, |settings| {
        settings.page = Some(Page::Settings(SettingsSection::Layout))
    });
    press(PREVIEW, &view, cx);
    assert!(!previewing(&view, cx));
}

#[gpui::test]
fn regression_the_paste_key_pastes_in_the_shell(cx: &mut TestAppContext) {
    // The preview's shortcut took Ctrl+Shift+V from the shell, so nothing was ever pasted.
    let (view, cx, folders) = with_tabs(markdown_open(), cx);
    shell(&view, folders[1].path(), cx);
    cx.write_to_clipboard(ClipboardItem::new_string("pasted".into()));
    let session = view.read_with(cx, |workspace, cx| {
        workspace.terminal.read(cx).session().cloned()
    });
    let session = session.expect("the shell's session");
    {
        // A busy shell: what would be written to it waits, where it can be told.
        let _busy = session.lock().expect("the session");
        assert!(!waiting_for_the_shell(&view, cx));
        press(PREVIEW, &view, cx);
        assert!(waiting_for_the_shell(&view, cx), "the clipboard's text");
        assert!(!previewing(&view, cx), "and the file stays as it was");
    }
    stop_shell(&view, cx);
}
