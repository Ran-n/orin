/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 09:04:45.692302
+ Revised: 	2026/12/10 00:38:53.442113
*/

//! Reopening a closed session from the list: what closing remembers, the 20 kept, the session
//! limit's note, the project they belong to, and handing the start to a worker.

use super::{
    AgentList, MAX_AGENT_SESSIONS,
    reopen::{Closed, MAX_CLOSED},
    session_tests::{Background, list_of, shared},
};
use crate::shell_data::ShellFolder;
use gpui::{Entity, TestAppContext};
use orin_agents::{Provider, Reopen, Start};
use orin_process::background::Workers;
use std::path::PathBuf;

/// Close the session at `index` after its agent said it is `id` and can be opened again `reopen`.
fn close_as(
    list: &Entity<AgentList>,
    (index, id, reopen): (usize, &str, Reopen),
    cx: &mut TestAppContext,
) {
    list.update(cx, |list, cx| {
        list.agents[index].view.update(cx, |view, _| {
            view.snapshot.session_id = Some(id.into());
            view.snapshot.reopen = reopen;
            view.snapshot.title = Some(format!("Task {id}"));
        });
        list.close(index, cx);
    });
}

fn last(list: &Entity<AgentList>, cx: &mut TestAppContext) -> Option<Closed> {
    list.read_with(cx, |list, _| list.closed.last().cloned())
}

#[gpui::test]
fn component_closing_remembers_how_to_open_the_session_again(cx: &mut TestAppContext) {
    let shared = shared(Background::Working, cx);
    let list = list_of(3, &shared, cx);
    close_as(&list, (0, "loaded", Reopen::Load), cx);
    let expected = Closed {
        provider: Provider::Claude,
        again: Start::Load("loaded".into()),
        title: Some("Task loaded".into()),
    };
    assert_eq!(last(&list, cx), Some(expected));
    close_as(&list, (0, "resumed", Reopen::Resume), cx);
    assert_eq!(
        last(&list, cx).map(|closed| closed.again),
        Some(Start::Resume("resumed".into()))
    );
    close_as(&list, (0, "neither", Reopen::None), cx);
    let count = list.read_with(cx, |list, _| list.closed.len());
    assert_eq!(
        count, 2,
        "a session its agent can't open again isn't remembered"
    );
}

#[gpui::test]
fn component_the_21st_closed_session_drops_the_oldest(cx: &mut TestAppContext) {
    let shared = shared(Background::Working, cx);
    // Room for every ending at once: with the usual four, a slow worker refused some closes, and
    // only the ones it took were remembered.
    shared.update(cx, |shared, _| {
        shared.workers = Some(Workers::new(1, MAX_CLOSED + 1).expect("a worker starts"));
    });
    let list = list_of(0, &shared, cx);
    for round in 0..=MAX_CLOSED {
        list.update(cx, |list, cx| super::session_tests::start(list, 1, cx));
        close_as(&list, (0, &round.to_string(), Reopen::Load), cx);
    }
    list.read_with(cx, |list, _| {
        assert_eq!(list.closed.len(), MAX_CLOSED);
        assert_eq!(
            list.closed.last().map(|closed| closed.again.clone()),
            Some(Start::Load(MAX_CLOSED.to_string()))
        );
        assert_eq!(
            list.closed.oldest().map(|closed| closed.again.clone()),
            Some(Start::Load("1".into())),
            "the first one closed dropped off"
        );
    });
}

#[gpui::test]
fn component_at_eight_sessions_reopening_shows_the_limit_and_keeps_the_session(
    cx: &mut TestAppContext,
) {
    let shared = shared(Background::Working, cx);
    let list = list_of(MAX_AGENT_SESSIONS, &shared, cx);
    close_as(&list, (0, "kept", Reopen::Load), cx);
    list.update(cx, |list, cx| super::session_tests::start(list, 1, cx));
    list.update(cx, AgentList::reopen_last);
    let banner = shared.read_with(cx, |shared, _| shared.error.clone());
    assert!(
        banner.is_some_and(|said| said.contains("the most at once")),
        "the limit's note shows"
    );
    assert!(
        last(&list, cx).is_some(),
        "it can be reopened once one is closed"
    );
    assert!(!list.read_with(cx, |list, _| list.launching));
}

#[gpui::test]
fn component_reopening_hands_the_start_to_a_worker_and_forgets_it(cx: &mut TestAppContext) {
    let shared = shared(Background::Working, cx);
    let list = list_of(2, &shared, cx);
    // A stand-in that doesn't exist: the start fails on the worker, never reaching a real agent.
    list.update(cx, |list, _| {
        list.test_agent = Some(PathBuf::from("no-such-orin-test-agent"))
    });
    close_as(&list, (0, "again", Reopen::Load), cx);
    list.update(cx, AgentList::reopen_last);
    list.read_with(cx, |list, _| {
        assert!(list.launching, "the start is under way");
        assert!(list.closed.is_empty());
    });
    list.update(cx, AgentList::reopen_last);
    assert!(
        list.read_with(cx, |list, _| list.closed.is_empty()),
        "none left: nothing happens"
    );
}

#[gpui::test]
fn component_switching_or_closing_the_project_forgets_the_closed_sessions(cx: &mut TestAppContext) {
    let shared = shared(Background::Working, cx);
    let list = list_of(2, &shared, cx);
    close_as(&list, (0, "first", Reopen::Load), cx);
    let same = ShellFolder {
        root: PathBuf::from("project"),
        generation: 1,
    };
    list.update(cx, |list, _| list.set_folder(Some(same)));
    assert!(last(&list, cx).is_some(), "the same project keeps them");
    let other = ShellFolder {
        root: PathBuf::from("other"),
        generation: 2,
    };
    list.update(cx, |list, _| list.set_folder(Some(other)));
    assert!(last(&list, cx).is_none());
    close_as(&list, (0, "second", Reopen::Load), cx);
    list.update(cx, |list, _| list.set_folder(None));
    assert!(last(&list, cx).is_none());
}
