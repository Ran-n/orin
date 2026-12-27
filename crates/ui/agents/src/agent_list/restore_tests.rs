/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 10:21:47.158807
+ Revised: 	2026/12/27 04:04:00.174415
*/

//! Bringing back the sessions open when the project closed: what closing keeps (order, selection,
//! the step cut off), the starts one after another, the selection once all are back, and what an
//! interrupted session is told.

use super::{
    AgentList, AgentStarted,
    session_tests::{Background, list_of, shared},
};
use crate::{shared::SharedAccess, shell_data::Workplace};
use gpui::{Entity, TestAppContext};
use orin_agents::{
    AgentMessage, AgentStatus, MessageRole, Provider, Reopen,
    history::{self, History, OpenAtClose, OpenSession, SessionRecord},
};
use orin_settings::AfterRestart;
use std::path::Path;

/// The session at `index` said `id`, in `status`, after the user spoke to it.
fn spoken(
    list: &Entity<AgentList>,
    (index, id, status): (usize, &str, AgentStatus),
    cx: &mut TestAppContext,
) {
    list.update(cx, |list, cx| {
        list.agents[index].view.update(cx, |view, _| {
            let snapshot = &mut view.snapshot;
            snapshot.session_id = Some(id.into());
            snapshot.reopen = Reopen::Load;
            snapshot.status = status;
            snapshot
                .messages
                .push(AgentMessage::new(MessageRole::User, format!("Task {id}")).into());
        });
    });
}

fn read(root: &Path, list: &Entity<AgentList>, cx: &mut TestAppContext) {
    let history = History::load(root, Path::new("project")).unwrap();
    list.update(cx, |list, cx| {
        list.set_history_root(Some(root.to_path_buf()));
        list.history_read(1, Ok(history), cx);
    });
}

fn record(id: &str) -> SessionRecord {
    SessionRecord {
        provider: Provider::Claude,
        session_id: id.into(),
        title: format!("Task {id}"),
        // Now: a session last used long ago would be pruned before it is brought back.
        last_active: history::seconds(std::time::SystemTime::now()),
        reopen: Reopen::Load,
    }
}

fn open(id: &str) -> OpenSession {
    OpenSession {
        provider: Provider::Claude,
        session_id: id.into(),
        interrupted: false,
    }
}

/// A session whose step the close cut off.
fn cut(id: &str) -> OpenSession {
    OpenSession {
        interrupted: true,
        ..open(id)
    }
}

#[gpui::test]
fn component_closing_keeps_the_open_sessions_in_order_with_the_selection(cx: &mut TestAppContext) {
    let root = tempfile::tempdir().unwrap();
    let shared = shared(Background::Working, cx);
    let list = list_of(3, &shared, cx);
    read(root.path(), &list, cx);
    spoken(&list, (0, "first", AgentStatus::Ready), cx);
    // The second was never spoken to: it has nothing to bring back.
    spoken(&list, (2, "third", AgentStatus::Working), cx);
    list.update(cx, |list, cx| list.select(2, cx));
    let history = list
        .update(cx, |list, cx| list.history_at_close(cx))
        .unwrap();
    let kept = history.open_at_close().clone();
    assert_eq!(
        kept,
        OpenAtClose {
            sessions: vec![open("first"), cut("third")],
            selected: Some(1),
        }
    );
    let ids: Vec<&str> = history
        .sessions()
        .iter()
        .map(|record| record.session_id.as_str())
        .collect();
    assert!(
        ids.contains(&"third"),
        "a session still working is recorded too: {ids:?}"
    );
}

#[gpui::test]
fn component_open_sessions_start_one_after_another_then_the_selection_comes_back(
    cx: &mut TestAppContext,
) {
    let root = tempfile::tempdir().unwrap();
    let mut history = History::load(root.path(), Path::new("project")).unwrap();
    for id in ["a", "b"] {
        history.record(record(id));
    }
    history.set_open(OpenAtClose {
        sessions: vec![open("b"), open("a")],
        selected: Some(0),
    });
    history.save().unwrap();
    let shared = shared(Background::Working, cx);
    let list = list_of(0, &shared, cx);
    list.update(cx, |list, _| {
        list.test_agent = Some("no-such-orin-test-agent".into())
    });
    read(root.path(), &list, cx);
    list.read_with(cx, |list, _| {
        assert!(list.launching, "the first is starting");
        assert_eq!(list.restore_queue_len(), 1, "the second waits its turn");
    });
    // Each start answers; the next one starts then, and once all have, the selection is back.
    for _ in 0..2 {
        list.update(cx, |list, cx| {
            let started = AgentStarted {
                place: Workplace::Project(list.folder.clone().unwrap()),
                provider: Provider::Claude,
                result: Ok(crate::test_session::session()),
            };
            list.agent_ready(started, cx);
        });
    }
    list.read_with(cx, |list, cx| {
        assert_eq!(list.restore_queue_len(), 0);
        assert_eq!(list.project_count(), 2);
        assert_eq!(list.selected_session(cx), Some(0));
    });
    let kept = list.read_with(cx, |list, _| list.history.loaded.clone());
    let (_, mut kept) = kept.expect("the history is read");
    assert_eq!(kept.take_open(), (Vec::new(), None), "brought back once");
}

#[gpui::test]
fn component_an_interrupted_session_is_told_why_it_stopped_with_the_choice_off(
    cx: &mut TestAppContext,
) {
    let root = tempfile::tempdir().unwrap();
    let shared = shared(Background::Working, cx);
    let list = list_of(1, &shared, cx);
    read(root.path(), &list, cx);
    list.update(cx, |list, cx| {
        list.edit_settings(cx, |settings| {
            settings.agent_chat.after_restart = AfterRestart::Wait;
        });
        let view = list.agents[0].view.entity_id();
        list.restore.interrupted.push(view);
    });
    spoken(&list, (0, "cut", AgentStatus::Ready), cx);
    list.update(cx, |list, cx| list.continue_interrupted(cx));
    let said = list.read_with(cx, |list, _| {
        let session = list.agents[0].session.lock().unwrap();
        session
            .snapshot()
            .messages
            .iter()
            .map(|m| m.text.clone())
            .collect::<Vec<_>>()
    });
    assert!(
        said.iter()
            .any(|text| text == crate::texts::conversation::interrupted()),
        "{said:?}"
    );
    list.read_with(cx, |list, _| {
        assert!(list.restore.interrupted.is_empty(), "told once")
    });
}
