// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/25 16:26:14.665427
//+ Revised: 	2026/11/26 17:52:21.020111
// -----------------------------------------------------------------------------

//! Opening the folder that is already open, which leaves everything in it as it is, and a folder
//! change whose working agents finished, which nothing holds any more.

use super::{
    draw, edit,
    folder::{
        add_agent, answer_all, answer_until, folder, open_folder, root_of, show_file, start_workers,
    },
    has, open,
    tab_keys::three_tabs,
};
use crate::{
    menus::{Menu, MenuPress},
    shared::SharedAccess,
    workspace::Workspace,
};
use gpui::{Entity, EntityId, TestAppContext, VisualTestContext};
use orin_agents::AgentStatus;
use orin_process::launch::native_path;
use std::path::{Path, PathBuf};
use tempfile::TempDir;

/// A window with a folder open, three of its files in tabs and one in its editor, one of its
/// folders expanded and an agent in `status`.
fn in_use(
    status: AgentStatus,
    cx: &mut TestAppContext,
) -> (Entity<Workspace>, &mut VisualTestContext, [TempDir; 2]) {
    let (view, cx, store) = open(three_tabs(), cx);
    let files = folder();
    std::fs::create_dir(files.path().join("src")).expect("a folder");
    open_folder(&view, files.path(), cx);
    show_file(&view, 0, cx);
    edit(&view, cx, |settings| {
        settings.expanded_folders = [PathBuf::from("src")].into_iter().collect()
    });
    add_agent(&view, status, cx);
    start_workers(&view, cx);
    (view, cx, [store, files])
}

/// What tells the open folder, and the editor in it, from the ones opened anew.
#[derive(Debug, PartialEq)]
struct Opened {
    generation: u64,
    editor: Option<EntityId>,
}

fn opened(view: &Entity<Workspace>, cx: &mut VisualTestContext) -> Opened {
    view.read_with(cx, |workspace, cx| Opened {
        generation: workspace.project_model.read(cx).generation,
        editor: workspace
            .code_view
            .read(cx)
            .editor
            .as_ref()
            .map(Entity::entity_id),
    })
}

/// Nothing of the open folder was left: its agent, tabs, editor, expanded folder and generation.
fn assert_untouched(
    view: &Entity<Workspace>,
    (before, files): (&Opened, &TempDir),
    cx: &mut VisualTestContext,
) {
    answer_until(view, cx, |_, model| !model.loading);
    answer_all(view, cx);
    assert!(before.editor.is_some(), "a file was open");
    assert_eq!(&opened(view, cx), before, "its answers and editor count");
    view.read_with(cx, |workspace, cx| {
        let model = workspace.project_model.read(cx);
        assert_eq!(model.root().map(Path::to_path_buf), root_of(files.path()));
        assert_eq!(workspace.agent_list.read(cx).agents.len(), 1, "its agent");
        let settings = workspace.settings(cx);
        assert_eq!(settings.layout.workbench.groups.tabs[0].len(), 3, "tabs");
        assert_eq!(settings.expanded_folders.len(), 1, "expanded");
        assert_eq!(settings.page, None);
        assert_eq!(workspace.error(cx), None, "nothing to ask about");
    });
}

#[gpui::test]
fn regression_opening_the_open_folder_again_keeps_its_agents_and_tabs(cx: &mut TestAppContext) {
    // It was left and opened anew: its agents stopped, its tabs and expanded folders forgotten.
    let (view, cx, folders) = in_use(AgentStatus::Ready, cx);
    let before = opened(&view, cx);
    view.update(cx, |workspace, cx| {
        workspace.open_project(folders[1].path().to_owned(), cx)
    });
    assert_untouched(&view, (&before, &folders[1]), cx);
}

#[gpui::test]
fn regression_an_open_folder_reached_by_another_path_is_not_left(cx: &mut TestAppContext) {
    // Only the loaded folder's own path says it is the one already open.
    let (view, cx, folders) = in_use(AgentStatus::Ready, cx);
    let before = opened(&view, cx);
    let roundabout = folders[1].path().join("src").join("..");
    view.update(cx, |workspace, cx| workspace.open_project(roundabout, cx));
    assert_untouched(&view, (&before, &folders[1]), cx);
}

#[gpui::test]
fn regression_a_working_agent_does_not_hold_staying_in_its_folder(cx: &mut TestAppContext) {
    // The banner asked to stop the agent just to stay where it works.
    let (view, cx, folders) = in_use(AgentStatus::Working, cx);
    let before = opened(&view, cx);
    let recent = native_path(&root_of(folders[1].path()).expect("the folder's root"));
    view.update(cx, |workspace, cx| {
        workspace.open_project(recent, cx);
        assert_eq!(workspace.held, None);
    });
    assert_untouched(&view, (&before, &folders[1]), cx);
}

#[gpui::test]
fn regression_the_open_folder_is_not_offered_again_in_the_project_menu(cx: &mut TestAppContext) {
    let (view, cx, folders) = in_use(AgentStatus::Ready, cx);
    let root = root_of(folders[1].path()).expect("the folder's root");
    let elsewhere = folders[0].path().to_owned();
    edit(&view, cx, |settings| {
        settings.recent_projects = vec![native_path(&root), elsewhere]
    });
    draw(&view, 1440., cx);
    cx.update(|window, cx| {
        view.update(cx, |workspace, cx| {
            let press = MenuPress::new(Menu::Project, "project-menu-button");
            workspace.toggle_menu(press, window, cx)
        })
    });
    assert!(has(&draw(&view, 1440., cx), "project-menu-recent-0"));
    view.read_with(cx, |workspace, _| {
        let controls = workspace.controls.borrow();
        assert!(!controls["project-menu-recent-0"].enabled, "already open");
        assert!(controls["project-menu-recent-1"].enabled);
    });
}

#[gpui::test]
fn regression_a_finished_agent_no_longer_holds_the_folder(cx: &mut TestAppContext) {
    // The banner went on saying an agent was working, and offering to stop it.
    let (view, cx, _folders) = in_use(AgentStatus::Working, cx);
    view.update(cx, |workspace, cx| workspace.close_project(cx));
    assert!(has(&draw(&view, 1440., cx), "stop-agents-continue"));
    view.update(cx, |workspace, cx| {
        let list = workspace.agent_list.clone();
        list.update(cx, |list, cx| {
            let agent = list.agents[0].view.clone();
            agent.update(cx, |view, _| view.snapshot.status = AgentStatus::Ready);
            cx.notify();
        });
    });
    cx.run_until_parked();
    view.read_with(cx, |workspace, cx| {
        assert_eq!(workspace.held, None);
        assert_eq!(workspace.error(cx), None);
    });
}

#[gpui::test]
fn regression_work_no_worker_takes_still_runs_off_the_ui_thread_without_a_banner(
    cx: &mut TestAppContext,
) {
    // Reopening the open folder dropped its spare watcher here when no worker took it, and the
    // banner said "busy" though the folder stayed open as it was.
    let (view, cx, _folders) = in_use(AgentStatus::Ready, cx);
    let shared = view.read_with(cx, |workspace, _| workspace.shared.clone());
    shared.update(cx, |shared, _| shared.workers = None);
    let (done, ran) = std::sync::mpsc::channel();
    view.read_with(cx, |workspace, cx| {
        let work = move || {
            done.send(std::thread::current().id())
                .expect("the test waits")
        };
        workspace.run_off_the_ui_thread("orin-test-off-ui", work, cx);
        assert_eq!(workspace.error(cx), None);
    });
    let ran_on = ran.recv_timeout(std::time::Duration::from_secs(10));
    assert_ne!(ran_on, Ok(std::thread::current().id()), "it ran here");
    assert!(ran_on.is_ok(), "it ran");
}
