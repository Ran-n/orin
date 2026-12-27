/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 09:52:26.389588
+ Revised: 	2026/12/27 04:03:59.262194
*/

//! The project's past sessions in the list: a finished turn records its session and writes the
//! file; reopening one starts it as a closed one, or selects it when open; the × and a failed
//! reopen forget it.

use super::{
    AgentList,
    session_tests::{Background, list_of, shared},
};
use gpui::{Entity, TestAppContext};
use orin_agents::{
    AgentMessage, AgentStatus, MessageRole, Provider, REOPEN_FAILED, Reopen,
    history::{self, History, SessionRecord},
};
use std::{
    path::Path,
    time::{Duration, Instant},
};

/// A list of `count` sessions whose project history is read from `root`.
fn with_history(root: &Path, count: usize, cx: &mut TestAppContext) -> Entity<AgentList> {
    let shared = shared(Background::Working, cx);
    let list = list_of(count, &shared, cx);
    let history = History::load(root, Path::new("project")).unwrap();
    list.update(cx, |list, cx| {
        list.set_history_root(Some(root.to_path_buf()));
        list.history_read(1, Ok(history), cx);
    });
    list
}

/// The session at `index` said `id` and has finished a turn the user started.
fn spoken(list: &Entity<AgentList>, (index, id): (usize, &str), cx: &mut TestAppContext) {
    list.update(cx, |list, cx| {
        list.agents[index].view.update(cx, |view, _| {
            let snapshot = &mut view.snapshot;
            snapshot.session_id = Some(id.into());
            snapshot.reopen = Reopen::Load;
            snapshot.status = AgentStatus::Ready;
            snapshot
                .messages
                .push(AgentMessage::new(MessageRole::User, format!("Task {id}")).into());
        });
    });
}

fn ids(list: &Entity<AgentList>, cx: &mut TestAppContext) -> Vec<String> {
    list.read_with(cx, |list, _| {
        list.past_sessions()
            .iter()
            .map(|record| record.session_id.clone())
            .collect()
    })
}

/// Wait for the background write to put `count` sessions in the file; a busy disk takes seconds.
fn written(root: &Path, count: usize) -> bool {
    let deadline = Instant::now() + Duration::from_secs(30);
    while Instant::now() < deadline {
        let file = history::file_for(root, Path::new("project"));
        if std::fs::read(&file).is_ok()
            && History::load(root, Path::new("project"))
                .unwrap()
                .sessions()
                .len()
                == count
        {
            return true;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    false
}

#[gpui::test]
fn component_a_finished_turn_records_the_session_and_writes_it(cx: &mut TestAppContext) {
    let root = tempfile::tempdir().unwrap();
    let list = with_history(root.path(), 2, cx);
    list.update(cx, |list, cx| list.record_sessions(cx));
    assert!(ids(&list, cx).is_empty(), "nothing said yet");
    spoken(&list, (0, "first"), cx);
    list.update(cx, |list, cx| list.record_sessions(cx));
    assert_eq!(ids(&list, cx), ["first"]);
    let title = list.read_with(cx, |list, _| list.past_sessions()[0].title.clone());
    assert_eq!(title, "Task first");
    assert!(written(root.path(), 1), "the record reaches its file");
    spoken(&list, (1, "second"), cx);
    list.update(cx, |list, cx| list.record_sessions(cx));
    assert_eq!(ids(&list, cx).len(), 2);
    assert!(written(root.path(), 2));
}

#[gpui::test]
fn component_an_open_past_session_is_selected_not_opened_again(cx: &mut TestAppContext) {
    let root = tempfile::tempdir().unwrap();
    let list = with_history(root.path(), 3, cx);
    spoken(&list, (0, "open"), cx);
    list.update(cx, |list, cx| list.select(2, cx));
    let record = record("open", Reopen::Load);
    list.update(cx, |list, cx| list.reopen_past(&record, cx));
    list.read_with(cx, |list, cx| {
        assert_eq!(list.selected_session(cx), Some(0));
        assert!(!list.launching, "not started a second time");
    });
}

#[gpui::test]
fn component_a_closed_past_session_starts_as_a_closed_one_does(cx: &mut TestAppContext) {
    let root = tempfile::tempdir().unwrap();
    let list = with_history(root.path(), 1, cx);
    list.update(cx, |list, _| {
        list.test_agent = Some("no-such-orin-test-agent".into())
    });
    list.update(cx, |list, cx| {
        list.reopen_past(&record("gone", Reopen::Load), cx)
    });
    assert!(list.read_with(cx, |list, _| list.launching));
}

#[gpui::test]
fn component_the_x_and_a_failed_reopen_forget_the_session(cx: &mut TestAppContext) {
    let root = tempfile::tempdir().unwrap();
    let list = with_history(root.path(), 2, cx);
    spoken(&list, (0, "kept"), cx);
    spoken(&list, (1, "dropped"), cx);
    list.update(cx, |list, cx| list.record_sessions(cx));
    list.update(cx, |list, cx| {
        list.forget_past_session(Provider::Claude, "dropped", cx)
    });
    assert_eq!(ids(&list, cx), ["kept"]);
    list.update(cx, |list, cx| {
        list.agents[0].view.update(cx, |view, _| {
            view.snapshot.status = AgentStatus::Failed;
            view.snapshot.failure_cause = Some(orin_agents::FailureCause::NotReopened);
            view.snapshot.error = Some(format!("{REOPEN_FAILED}the agent no longer has it."));
        });
        list.forget_unreopenable(cx);
    });
    assert!(ids(&list, cx).is_empty());
    assert!(written(root.path(), 0));
}

fn record(id: &str, reopen: Reopen) -> SessionRecord {
    SessionRecord {
        provider: Provider::Claude,
        session_id: id.into(),
        title: format!("Task {id}"),
        last_active: 1,
        reopen,
    }
}
