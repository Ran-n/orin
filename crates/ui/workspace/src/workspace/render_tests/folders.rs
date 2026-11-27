// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/23 17:22:35.337106
//+ Revised: 	2026/11/24 07:51:58.191690
// -----------------------------------------------------------------------------

//! Opening and closing folders: one that can't be opened costs nothing, edits and working agents
//! hold a switch, and what followed the old folder's agents sees them go.

use super::{
    draw,
    folder::{
        add_agent, answer_until, edit_file, folder, keeps_edit, open_folder, root_of, start_workers,
    },
    has, open,
};
use crate::{
    shared::SharedAccess,
    workspace::{FolderChange, Held, Workspace},
};
use gpui::{Entity, TestAppContext, VisualTestContext, point, px};
use orin_agents::AgentStatus;
use orin_settings::{Page, WorkspaceSettings};
use std::{
    cell::Cell,
    path::{Path, PathBuf},
    rc::Rc,
};

fn root(view: &Entity<Workspace>, cx: &mut VisualTestContext) -> Option<PathBuf> {
    view.read_with(cx, |workspace, cx| {
        workspace
            .project_model
            .read(cx)
            .root()
            .map(Path::to_path_buf)
    })
}

fn error(view: &Entity<Workspace>, cx: &mut VisualTestContext) -> Option<String> {
    view.read_with(cx, |workspace, cx| workspace.error(cx).map(str::to_owned))
}

#[gpui::test]
fn regression_a_folder_that_cannot_open_leaves_the_open_one_as_it_was(cx: &mut TestAppContext) {
    let (view, cx, _store) = open(WorkspaceSettings::default(), cx);
    let files = folder();
    open_folder(&view, files.path(), cx);
    add_agent(&view, AgentStatus::Ready, cx);
    start_workers(&view, cx);
    let generation = view.read_with(cx, |workspace, cx| {
        workspace.project_model.read(cx).generation
    });
    view.update(cx, |workspace, cx| {
        workspace.open_project(files.path().join("missing"), cx);
        assert!(workspace.project_model.read(cx).loading);
    });
    assert_eq!(root(&view, cx), root_of(files.path()), "kept while loading");
    answer_until(&view, cx, |_, model| !model.loading);
    assert_eq!(
        root(&view, cx),
        root_of(files.path()),
        "and after it failed"
    );
    assert!(error(&view, cx).is_some(), "it says why");
    view.read_with(cx, |workspace, cx| {
        assert_eq!(workspace.agent_list.read(cx).agents.len(), 1);
        assert_eq!(workspace.settings(cx).page, None, "not Welcome");
        let model = workspace.project_model.read(cx);
        assert_eq!(model.generation, generation, "its answers still count");
    });
}

#[gpui::test]
fn component_a_folder_that_opens_takes_the_place_of_the_open_one(cx: &mut TestAppContext) {
    let (view, cx, _store) = open(WorkspaceSettings::default(), cx);
    let (files, other) = (folder(), folder());
    open_folder(&view, files.path(), cx);
    add_agent(&view, AgentStatus::Ready, cx);
    start_workers(&view, cx);
    view.update(cx, |workspace, cx| {
        workspace.open_project(other.path().to_owned(), cx)
    });
    answer_until(&view, cx, |_, model| !model.loading);
    assert_eq!(root(&view, cx), root_of(other.path()));
    view.read_with(cx, |workspace, cx| {
        assert!(workspace.agent_list.read(cx).agents.is_empty(), "stopped");
        assert_eq!(workspace.settings(cx).page, None);
        assert_eq!(workspace.settings(cx).project, root_of(other.path()));
    });
}

#[gpui::test]
fn regression_edits_made_while_a_folder_loads_hold_the_switch(cx: &mut TestAppContext) {
    let mut settings = WorkspaceSettings {
        selected_file: Some(PathBuf::from("a.rs")),
        ..WorkspaceSettings::default()
    };
    settings.layout.workbench.groups.tabs[0].push(PathBuf::from("a.rs"));
    let (view, cx, _store) = open(settings, cx);
    let (files, other) = (folder(), folder());
    open_folder(&view, files.path(), cx);
    start_workers(&view, cx);
    view.update(cx, |workspace, cx| {
        workspace.open_project(other.path().to_owned(), cx)
    });
    edit_file(&view, 0, cx);
    answer_until(&view, cx, |_, model| !model.loading);
    assert_eq!(root(&view, cx), root_of(files.path()));
    assert!(keeps_edit(&view, 0, cx));
    assert!(error(&view, cx).is_some());
}

#[gpui::test]
fn regression_a_working_agent_holds_the_switch_until_the_user_continues(cx: &mut TestAppContext) {
    let (view, cx, _store) = open(WorkspaceSettings::default(), cx);
    let files = folder();
    open_folder(&view, files.path(), cx);
    add_agent(&view, AgentStatus::Working, cx);
    start_workers(&view, cx);
    view.update(cx, |workspace, cx| workspace.close_project(cx));
    assert_eq!(root(&view, cx), root_of(files.path()), "held");
    assert!(has(&draw(&view, 1440., cx), "stop-agents-continue"));
    view.update(cx, |workspace, cx| {
        let held = Some(Held::FolderChange(FolderChange::Close));
        assert_eq!(workspace.held, held);
        workspace.stop_agents_and_change(FolderChange::Close, cx);
    });
    assert_eq!(root(&view, cx), None);
    answer_until(&view, cx, |_, model| !model.loading);
    assert_eq!(error(&view, cx), None);
    view.read_with(cx, |workspace, cx| {
        assert_eq!(workspace.settings(cx).page, Some(Page::Welcome));
    });
}

#[gpui::test]
fn regression_an_agent_that_starts_working_while_a_folder_loads_holds_it(cx: &mut TestAppContext) {
    let (view, cx, _store) = open(WorkspaceSettings::default(), cx);
    let (files, other) = (folder(), folder());
    open_folder(&view, files.path(), cx);
    start_workers(&view, cx);
    view.update(cx, |workspace, cx| {
        workspace.open_project(other.path().to_owned(), cx)
    });
    add_agent(&view, AgentStatus::Working, cx);
    answer_until(&view, cx, |_, model| !model.loading);
    assert_eq!(root(&view, cx), root_of(files.path()));
    view.update(cx, |workspace, cx| {
        let Some(Held::FolderChange(change)) = workspace.held.clone() else {
            panic!("the switch waits");
        };
        workspace.stop_agents_and_change(change, cx);
    });
    answer_until(&view, cx, |_, model| !model.loading);
    assert_eq!(root(&view, cx), root_of(other.path()));
}

#[gpui::test]
fn regression_what_follows_the_agents_sees_a_closed_folders_go(cx: &mut TestAppContext) {
    let (view, cx, _store) = open(WorkspaceSettings::default(), cx);
    let files = folder();
    open_folder(&view, files.path(), cx);
    add_agent(&view, AgentStatus::Ready, cx);
    let told = Rc::new(Cell::new(0));
    let count = told.clone();
    let list = view.read_with(cx, |workspace, _| workspace.agent_list.clone());
    cx.update(|_, cx| {
        cx.observe(&list, move |list, cx| {
            assert!(list.read(cx).agents.is_empty(), "told once they are gone");
            count.set(count.get() + 1);
        })
        .detach()
    });
    view.update(cx, |workspace, cx| drop(workspace.detach_project(cx)));
    cx.run_until_parked();
    assert!(told.get() > 0);
    view.read_with(cx, |workspace, _| {
        assert!(
            workspace.mission.tiles.is_empty(),
            "no tile of a gone agent"
        );
    });
}

#[gpui::test]
fn regression_however_a_folder_closes_welcome_starts_at_its_top(cx: &mut TestAppContext) {
    // Only going to Welcome on purpose scrolled it back.
    let (view, cx, _store) = open(WorkspaceSettings::default(), cx);
    let files = folder();
    open_folder(&view, files.path(), cx);
    view.update(cx, |workspace, cx| {
        workspace
            .page_scrolls
            .welcome
            .set_offset(point(px(0.), px(-80.)));
        drop(workspace.detach_project(cx));
        assert_eq!(workspace.page_scrolls.welcome.offset().y, px(0.));
        assert_eq!(workspace.settings(cx).page, Some(Page::Welcome));
    });
}
