/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 16:35:21.443880
+ Revised: 	2026/12/02 16:35:21.443880
*/

//! Saving open files before a message goes: an unsaved document is on disk before the message is
//! sent; a document whose file changed on disk holds the message with a note; with Settings ›
//! Agents' choice off nothing is saved.

use super::{
    folder::{add_agent, answer_all, answer_until, edit_file, folder, open_folder, start_workers},
    open,
};
use crate::workspace::Workspace;
use gpui::{Entity, TestAppContext, VisualTestContext};
use orin_agents::AgentStatus;
use orin_settings::{BeforeSend, WorkspaceSettings};
use orin_ui_shared::editor::DiskState;
use std::{fs, path::PathBuf};
use tempfile::TempDir;

/// A project with `a.rs` edited and not saved, and an agent ready for a message.
fn edited(
    settings: WorkspaceSettings,
    cx: &mut TestAppContext,
) -> (Entity<Workspace>, &mut VisualTestContext, [TempDir; 2]) {
    let (view, cx, store) = open(settings, cx);
    let files = folder();
    open_folder(&view, files.path(), cx);
    start_workers(&view, cx);
    view.update(cx, |workspace, cx| {
        workspace.select_file(PathBuf::from("a.rs"), cx)
    });
    cx.run_until_parked();
    edit_file(&view, 0, cx);
    add_agent(&view, AgentStatus::Ready, cx);
    (view, cx, [store, files])
}

/// Write "hi" in the agent's box and send it.
fn send(view: &Entity<Workspace>, cx: &mut VisualTestContext) {
    let agent = view.read_with(cx, |workspace, cx| {
        workspace.agent_list.read(cx).agents[0].view.clone()
    });
    agent.update(cx, |agent, cx| {
        agent
            .composer
            .update(cx, |box_, cx| box_.replace(0..0, "hi", cx));
        agent.send_prompt(cx);
    });
    cx.run_until_parked();
}

fn holds(view: &Entity<Workspace>, cx: &mut VisualTestContext) -> bool {
    view.read_with(cx, |workspace, cx| {
        workspace.agent_list.read(cx).agents[0]
            .view
            .read(cx)
            .holds_message()
    })
}

fn on_disk(files: &TempDir) -> String {
    fs::read_to_string(files.path().join("a.rs")).expect("the file")
}

#[gpui::test]
fn component_an_unsaved_document_is_saved_before_the_message_goes(cx: &mut TestAppContext) {
    let (view, cx, [_store, files]) = edited(WorkspaceSettings::default(), cx);
    send(&view, cx);
    assert!(holds(&view, cx), "the message waits for the save");
    answer_until(&view, cx, |workspace, _| workspace.send_saves_idle());
    assert!(on_disk(&files).starts_with("edit "), "the edit is on disk");
    assert!(!holds(&view, cx), "then the message went");
}

#[gpui::test]
fn component_a_document_changed_on_disk_holds_the_message_with_a_note(cx: &mut TestAppContext) {
    let (view, cx, [_store, files]) = edited(WorkspaceSettings::default(), cx);
    view.update(cx, |workspace, cx| {
        let editor = workspace
            .code_view
            .read(cx)
            .editor
            .clone()
            .expect("the editor");
        editor.update(cx, |editor, _| editor.disk = DiskState::Conflict);
    });
    send(&view, cx);
    let error = view.read_with(cx, |workspace, cx| {
        workspace.agent_list.read(cx).agents[0]
            .view
            .read(cx)
            .error
            .clone()
    });
    assert!(error.is_some_and(|error| error.contains("changed on disk")));
    assert!(!holds(&view, cx));
    assert!(
        !on_disk(&files).starts_with("edit "),
        "nothing was written over it"
    );
}

#[gpui::test]
fn component_with_the_choice_off_nothing_is_saved(cx: &mut TestAppContext) {
    let mut settings = WorkspaceSettings::default();
    settings.agent_chat.before_send = BeforeSend::SendAtOnce;
    let (view, cx, [_store, files]) = edited(settings, cx);
    send(&view, cx);
    assert!(!holds(&view, cx));
    answer_all(&view, cx);
    assert!(!on_disk(&files).starts_with("edit "));
}
