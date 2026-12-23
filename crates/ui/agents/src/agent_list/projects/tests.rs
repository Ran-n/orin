/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 17:25:39.455119
+ Revised: 	2026/12/23 17:25:39.455119
*/

//! Sessions of a project set aside: they go on, stay their project's, and come back as they were.

use super::ProjectState;
use crate::{
    agent_list::{
        AgentList, AgentStarted,
        session_tests::{Background, list_of, shared},
    },
    shared::SharedAccess,
    shell_data::{OpenDocument, ShellFolder, Workplace},
    test_session::session,
};
use gpui::{Entity, EntityId, TestAppContext};
use orin_agents::{
    AgentStatus, Provider, Reopen,
    history::{History, OpenAtClose, OpenSession, SessionRecord},
};
use orin_settings::OpenProject;
use std::path::{Path, PathBuf};

fn folder(root: &str, generation: u64) -> ShellFolder {
    ShellFolder {
        root: root.into(),
        generation,
    }
}

/// `count` sessions in "project", which the window opened as generation 1.
fn project_with(count: usize, cx: &mut TestAppContext) -> Entity<AgentList> {
    let shared = shared(Background::Working, cx);
    let list = list_of(count, &shared, cx);
    list.update(cx, |list, cx| {
        list.told = Some(1);
        list.edit_settings(cx, |settings| {
            settings.open_projects = ["project", "other"]
                .map(|path| OpenProject {
                    path: path.into(),
                    ..OpenProject::default()
                })
                .into();
        });
    });
    list
}

/// Show the project at `root`, opened by the window as `generation`.
fn show(list: &Entity<AgentList>, (root, generation): (&str, u64), cx: &mut TestAppContext) {
    list.update(cx, |list, cx| {
        list.set_aside(cx);
        list.open_folder(Some(folder(root, generation)), cx);
    });
}

fn set_status(
    list: &Entity<AgentList>,
    (view, status): (EntityId, AgentStatus),
    cx: &mut TestAppContext,
) {
    list.update(cx, |list, cx| {
        let view = list.view_of(view).expect("the session goes on");
        view.update(cx, |view, _| view.snapshot.status = status);
    });
}

fn views(list: &Entity<AgentList>, cx: &mut TestAppContext) -> Vec<EntityId> {
    list.read_with(cx, |list, _| {
        list.project_sessions()
            .iter()
            .map(|tab| tab.view.entity_id())
            .collect()
    })
}

/// A session started for the project of `generation` arrives.
fn arrive(list: &Entity<AgentList>, (root, generation): (&str, u64), cx: &mut TestAppContext) {
    list.update(cx, |list, cx| {
        let started = AgentStarted {
            place: Workplace::Project(folder(root, generation)),
            provider: Provider::Claude,
            result: Ok(session()),
        };
        list.agent_ready(started, cx);
    });
}

#[gpui::test]
fn component_a_project_left_keeps_its_sessions_and_the_one_selected(cx: &mut TestAppContext) {
    let list = project_with(3, cx);
    list.update(cx, |list, cx| list.select(1, cx));
    let before = views(&list, cx);
    show(&list, ("other", 2), cx);
    assert!(views(&list, cx).is_empty(), "the other has none yet");
    list.read_with(cx, |list, _| {
        assert_eq!(list.sessions().len(), 3, "they still run");
        assert_eq!(list.every_tab().count(), 3);
        assert!(before.iter().all(|view| list.is_aside(*view)));
    });
    show(&list, ("project", 3), cx);
    assert_eq!(views(&list, cx), before);
    list.read_with(cx, |list, cx| {
        assert_eq!(list.selected_session(cx), Some(1));
        assert!(!list.is_aside(before[0]));
    });
}

#[gpui::test]
fn component_a_start_joins_the_project_it_was_asked_for(cx: &mut TestAppContext) {
    let list = project_with(1, cx);
    show(&list, ("other", 2), cx);
    arrive(&list, ("project", 1), cx);
    arrive(&list, ("other", 2), cx);
    assert_eq!(views(&list, cx).len(), 1, "only its own");
    show(&list, ("project", 3), cx);
    assert_eq!(views(&list, cx).len(), 2);
    // It keeps the generation its sessions started with, so a later start still finds it.
    arrive(&list, ("project", 1), cx);
    assert_eq!(views(&list, cx).len(), 3);
}

#[gpui::test]
fn component_rows_say_what_each_projects_agents_do(cx: &mut TestAppContext) {
    let list = project_with(2, cx);
    let agents = views(&list, cx);
    // Not polled: the stand-in agents end at once, which would be their news.
    set_status(&list, (agents[0], AgentStatus::Working), cx);
    set_status(&list, (agents[1], AgentStatus::Ready), cx);
    show(&list, ("other", 2), cx);
    let rows = list.read_with(cx, |list, cx| list.project_rows(cx));
    assert_eq!(rows[0].state, ProjectState::Working(1));
    assert_eq!(rows[1].state, ProjectState::NoAgents);
    assert!(rows[1].shown && !rows[0].shown);
    set_status(&list, (agents[0], AgentStatus::WaitingPermission), cx);
    list.update(cx, |list, cx| {
        list.follow_unread(cx);
        assert_eq!(list.needing_you(cx), 1, "counted in the window title");
        assert!(list.aside_busy(Path::new("project"), cx));
        assert!(!list.project_busy(cx), "nothing works in the one shown");
        assert_eq!(
            list.next_project_needing_you(cx),
            Some(PathBuf::from("project"))
        );
    });
    show(&list, ("project", 3), cx);
    let shown = list.read_with(cx, |list, cx| list.selected_session(cx));
    assert_eq!(shown, Some(0), "the one that asks");
}

#[gpui::test]
fn component_one_open_project_is_not_listed(cx: &mut TestAppContext) {
    let list = project_with(1, cx);
    list.update(cx, |list, cx| {
        list.edit_settings(cx, |settings| settings.open_projects.truncate(1));
        assert!(list.project_rows(cx).is_empty());
    });
}

#[gpui::test]
fn component_a_project_left_is_not_told_of_the_other_ones_file(cx: &mut TestAppContext) {
    let list = project_with(1, cx);
    let file = |path: &str| {
        Some(OpenDocument {
            path: path.into(),
            lines: None,
            selected: None,
        })
    };
    let left = views(&list, cx)[0];
    let sends = |list: &Entity<AgentList>, cx: &mut TestAppContext| {
        list.read_with(cx, |list, cx| {
            list.view_of(left)
                .unwrap()
                .read(cx)
                .context
                .document
                .clone()
        })
    };
    list.update(cx, |list, cx| list.set_open_document(file("a.rs"), cx));
    assert_eq!(sends(&list, cx), file("a.rs"));
    show(&list, ("other", 2), cx);
    list.update(cx, |list, cx| list.set_open_document(file("b.rs"), cx));
    assert_eq!(sends(&list, cx), None);
    show(&list, ("project", 3), cx);
    list.update(cx, |list, cx| list.set_open_document(file("c.rs"), cx));
    assert_eq!(sends(&list, cx), file("c.rs"));
}

#[gpui::test]
fn component_closing_a_project_left_hands_over_its_sessions_alone(cx: &mut TestAppContext) {
    let list = project_with(2, cx);
    show(&list, ("other", 2), cx);
    arrive(&list, ("other", 2), cx);
    let (stopped, history) =
        list.update(cx, |list, cx| list.detach_aside(Path::new("project"), cx));
    assert_eq!(stopped.len(), 2);
    assert!(history.is_none(), "it was never read");
    list.read_with(cx, |list, _| assert_eq!(list.every_tab().count(), 1));
}

fn record(id: &str) -> SessionRecord {
    SessionRecord {
        provider: Provider::Claude,
        session_id: id.into(),
        title: id.into(),
        last_active: orin_agents::history::seconds(std::time::SystemTime::now()),
        reopen: Reopen::Load,
    }
}

/// `project`'s history with `ids` open when it last closed.
fn history_of(root: &Path, project: &str, ids: &[&str]) -> History {
    let mut history = History::load(root, Path::new(project)).unwrap();
    for id in ids {
        history.record(record(id));
    }
    let sessions = ids.iter().map(|id| OpenSession {
        provider: Provider::Claude,
        session_id: (*id).into(),
        interrupted: false,
    });
    history.set_open(OpenAtClose {
        sessions: sessions.collect(),
        selected: Some(0),
    });
    history
}

fn open_ids(history: &History) -> Vec<&str> {
    let open = &history.open_at_close().sessions;
    open.iter().map(|open| open.session_id.as_str()).collect()
}

#[gpui::test]
fn component_sessions_still_to_come_back_wait_for_their_project_and_are_never_lost(
    cx: &mut TestAppContext,
) {
    let root = tempfile::tempdir().unwrap();
    let list = project_with(0, cx);
    let history = history_of(root.path(), "project", &["a", "b", "c"]);
    list.update(cx, |list, cx| {
        list.test_agent = Some("no-such-orin-test-agent".into());
        list.set_history_root(Some(root.path().to_owned()));
        list.history_read(1, Ok(history), cx);
        assert!(list.launching, "the first starts");
    });
    show(&list, ("other", 2), cx);
    arrive(&list, ("project", 1), cx);
    list.update(cx, |list, cx| {
        assert!(!list.launching, "the rest wait until it is shown");
        let histories = list.histories_at_close(cx);
        assert_eq!(histories.len(), 1);
        assert_eq!(open_ids(&histories[0]), ["b", "c"], "kept for next time");
    });
    show(&list, ("project", 3), cx);
    list.read_with(cx, |list, _| {
        assert!(list.launching, "the second starts");
        assert_eq!(list.restore_queue_len(), 1);
    });
}

#[gpui::test]
fn component_a_history_read_late_goes_to_its_own_project(cx: &mut TestAppContext) {
    let root = tempfile::tempdir().unwrap();
    let list = project_with(0, cx);
    show(&list, ("other", 2), cx);
    let history = history_of(root.path(), "project", &["a"]);
    list.update(cx, |list, cx| {
        list.history_read(1, Ok(history), cx);
        assert!(list.past_sessions().is_empty(), "not the one shown");
        assert!(!list.launching, "nor started unseen");
    });
    show(&list, ("project", 3), cx);
    list.read_with(cx, |list, _| {
        assert_eq!(list.past_sessions().len(), 1);
        assert!(list.launching);
    });
}
