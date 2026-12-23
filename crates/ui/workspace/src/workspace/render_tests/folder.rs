/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/23 17:22:34.971358
+ Revised: 	2026/12/23 17:26:00.847408
*/

//! What the tests of an open folder share: a folder with files in it, edits not saved yet, agent
//! sessions, and the work the window hands to its workers.

use super::{Entity, VisualTestContext, Workspace};
use crate::{
    agent_list::AgentStarted, events::Event, project_model::ProjectModel, shared::SharedAccess,
};
use orin_agents::{AgentSession, AgentStatus, Provider};
use orin_process::background::Workers;
use orin_project::Project;
use orin_settings::ViewerMode;
use std::{
    path::{Path, PathBuf},
    process::Command,
    time::Duration,
};
use tempfile::TempDir;

/// Longer than any work these tests wait for takes.
const PATIENCE: Duration = Duration::from_secs(30);

/// A folder with the files the tests open.
pub(super) fn folder() -> TempDir {
    let folder = TempDir::new().expect("a temporary folder");
    for file in ["a.rs", "b.md", "c.rs"] {
        std::fs::write(folder.path().join(file), "text\n").expect("a file");
    }
    folder
}

/// Open `folder` as the project, as its arrival from a worker does.
pub(super) fn open_folder(view: &Entity<Workspace>, folder: &Path, cx: &mut VisualTestContext) {
    let project = Project::open(folder).expect("the folder opens");
    let entries = project.list_dir(Path::new("")).expect("its files");
    view.update(cx, |workspace, cx| {
        workspace.shared.update(cx, |shared, _| {
            let root = project.root();
            shared.settings.project = Some(root.to_owned());
            let listed = orin_process::launch::native_path(root);
            shared.settings.keep_project_open(&listed);
        });
        workspace
            .project_model
            .update(cx, |model, cx| model.open(project, entries, cx));
        workspace.sync_project_folder(cx);
        workspace.clear_error(cx);
    });
}

/// Show `group`'s file in its editor.
pub(super) fn show_file(view: &Entity<Workspace>, group: usize, cx: &mut VisualTestContext) {
    view.update(cx, |workspace, cx| {
        let path = workspace.settings(cx).document_file(group).cloned();
        let path = path.expect("the group has a file open");
        let project = workspace.project_model.read(cx).project.clone();
        let file = project.expect("a folder is open").read_file(&path);
        let code = workspace.code_view_for(group).clone();
        code.update(cx, |code, cx| {
            code.file_loaded(file, cx);
            code.showing.shown = Some((path, ViewerMode::File));
        });
    });
}

/// Show `group`'s file in its editor with an edit not saved yet.
pub(super) fn edit_file(view: &Entity<Workspace>, group: usize, cx: &mut VisualTestContext) {
    show_file(view, group, cx);
    view.update(cx, |workspace, cx| {
        let editor = workspace.code_view_for(group).read(cx).editor.clone();
        let editor = editor.expect("the file's editor");
        editor.update(cx, |editor, cx| editor.replace(0..0, "edit ", cx));
    });
}

/// Whether `group`'s edit is still in its editor.
pub(super) fn keeps_edit(
    view: &Entity<Workspace>,
    group: usize,
    cx: &mut VisualTestContext,
) -> bool {
    view.read_with(cx, |workspace, cx| {
        let code = workspace.code_view_for(group).read(cx);
        code.editor
            .as_ref()
            .is_some_and(|editor| editor.read(cx).buffer().text().starts_with("edit "))
    })
}

/// Give the window an agent in `status`. Its process lists this test's cases and ends: only the
/// window's side of a session matters here.
pub(super) fn add_agent(view: &Entity<Workspace>, status: AgentStatus, cx: &mut VisualTestContext) {
    let mut command = Command::new(std::env::current_exe().expect("this test's program"));
    command.arg("--list");
    let folder = std::env::temp_dir();
    view.update(cx, |workspace, cx| {
        let started = AgentStarted {
            place: crate::shell_data::Workplace::Project(crate::shell_data::ShellFolder {
                root: "project".into(),
                generation: workspace.project_model.read(cx).generation,
            }),
            provider: Provider::Claude,
            result: AgentSession::spawn_command(Provider::Claude, command, &folder),
        };
        let list = workspace.agent_list.clone();
        list.update(cx, |list, cx| list.agent_ready(started, cx));
        let tab = list.read(cx).agents.last().expect("the agent was added");
        tab.view
            .clone()
            .update(cx, |view, _| view.snapshot.status = status);
    });
    cx.run_until_parked();
}

/// Let the window hand work to real workers.
pub(crate) fn start_workers(view: &Entity<Workspace>, cx: &mut VisualTestContext) {
    let workers = Workers::new(1, 16).expect("a worker");
    view.update(cx, |workspace, cx| {
        workspace
            .shared
            .update(cx, |shared, _| shared.workers = Some(workers))
    });
}

/// Apply what the workers answer until `done`.
pub(super) fn answer_until(
    view: &Entity<Workspace>,
    cx: &mut VisualTestContext,
    done: impl Fn(&Workspace, &ProjectModel) -> bool,
) {
    while !view.read_with(cx, |workspace, cx| {
        done(workspace, workspace.project_model.read(cx))
    }) {
        cx.update(|window, cx| {
            view.update(cx, |workspace, cx| {
                let event = workspace.receiver.recv_timeout(PATIENCE);
                workspace.apply_event(event.expect("a worker answers"), window, cx);
            })
        });
    }
}

/// Apply everything the workers were asked for before this. They run one job after another, so
/// the answer to a job asked for now comes last.
pub(super) fn answer_all(view: &Entity<Workspace>, cx: &mut VisualTestContext) {
    let last = PathBuf::from("asked for last");
    view.update(cx, |workspace, cx| {
        let sender = workspace.sender.clone();
        let answer = Event::RecoveryChecked(Some(last.clone()));
        let asked = workspace.submit(move || sender.send(answer).expect("a window"), cx);
        assert!(asked, "the workers take it");
    });
    answer_until(view, cx, |workspace, _| {
        workspace.recovery_notice.as_ref() == Some(&last)
    });
}

/// The path a project opened at `folder` has.
pub(super) fn root_of(folder: &Path) -> Option<PathBuf> {
    let project = Project::open(folder).expect("the folder opens");
    Some(project.root().to_owned())
}
