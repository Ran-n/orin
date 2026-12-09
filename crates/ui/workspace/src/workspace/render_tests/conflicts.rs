/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 16:35:21.409618
+ Revised: 	2026/12/02 16:35:21.409618
*/

//! Resolve with agent from the window: the project's conflicted files, read from the Git status
//! when asked, go to the selected agent as one message; with none left, nothing is sent.

use super::{
    folder::{add_agent, folder, open_folder},
    open,
};
use crate::workspace::Workspace;
use gpui::{Entity, TestAppContext, VisualTestContext};
use orin_agents::AgentStatus;
use orin_project::{FileStatus, GitStatus};
use orin_settings::WorkspaceSettings;
use std::path::{Path, PathBuf};

fn set_status(view: &Entity<Workspace>, files: &[(&str, FileStatus)], cx: &mut VisualTestContext) {
    view.update(cx, |workspace, cx| {
        workspace.project_model.update(cx, |model, _| {
            let mut git = GitStatus::default();
            for (path, status) in files {
                git.files.insert((*path).into(), *status);
            }
            model.git = Some(git);
        });
    });
}

fn queued(view: &Entity<Workspace>, cx: &mut VisualTestContext) -> Vec<String> {
    view.read_with(cx, |workspace, cx| {
        let agent = workspace.agent_list.read(cx).agents[0].view.read(cx);
        agent
            .queue
            .messages()
            .map(|draft| draft.text.clone())
            .collect()
    })
}

#[gpui::test]
fn component_every_conflicted_file_goes_to_the_agent_in_one_message(cx: &mut TestAppContext) {
    let (view, cx, _store) = open(WorkspaceSettings::default(), cx);
    let files = folder();
    open_folder(&view, files.path(), cx);
    add_agent(&view, AgentStatus::Working, cx);
    let conflicts = [
        ("c.rs", FileStatus::Conflict),
        ("a.rs", FileStatus::Conflict),
        ("b.md", FileStatus::Modified),
    ];
    set_status(&view, &conflicts, cx);
    let sent = view.update(cx, |workspace, cx| {
        assert_eq!(
            workspace.conflicted_files(cx),
            [PathBuf::from("a.rs"), PathBuf::from("c.rs")]
        );
        assert!(workspace.is_conflicted(Path::new("a.rs"), cx));
        assert!(!workspace.is_conflicted(Path::new("b.md"), cx));
        workspace.resolve_conflicts(None, cx)
    });
    assert!(sent);
    let waiting = queued(&view, cx);
    assert_eq!(waiting.len(), 1, "it waits while the agent works");
    assert!(waiting[0].ends_with("@a.rs @c.rs"), "{}", waiting[0]);
}

#[gpui::test]
fn component_one_files_entry_names_only_that_file(cx: &mut TestAppContext) {
    let (view, cx, _store) = open(WorkspaceSettings::default(), cx);
    let files = folder();
    open_folder(&view, files.path(), cx);
    add_agent(&view, AgentStatus::Working, cx);
    set_status(
        &view,
        &[
            ("a.rs", FileStatus::Conflict),
            ("c.rs", FileStatus::Conflict),
        ],
        cx,
    );
    view.update(cx, |workspace, cx| {
        workspace.resolve_conflicts(Some("c.rs".into()), cx)
    });
    let waiting = queued(&view, cx);
    assert!(waiting[0].contains("this file"), "{}", waiting[0]);
    assert!(waiting[0].ends_with(": @c.rs"), "{}", waiting[0]);
    assert!(!waiting[0].contains("@a.rs"), "{}", waiting[0]);
}

#[gpui::test]
fn component_with_no_conflict_left_nothing_is_sent(cx: &mut TestAppContext) {
    let (view, cx, _store) = open(WorkspaceSettings::default(), cx);
    let files = folder();
    open_folder(&view, files.path(), cx);
    add_agent(&view, AgentStatus::Working, cx);
    set_status(&view, &[("a.rs", FileStatus::Modified)], cx);
    let sent = view.update(cx, |workspace, cx| workspace.resolve_conflicts(None, cx));
    assert!(!sent);
    assert!(queued(&view, cx).is_empty());
}
