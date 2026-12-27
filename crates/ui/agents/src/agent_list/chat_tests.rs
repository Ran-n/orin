/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/01 05:58:34.278019
+ Revised: 	2026/12/27 04:03:58.252216
*/

//! Chats in the list: when one can start, where it is listed, and what ends with it; and that the
//! project's comings and goings leave chats alone.

use super::{
    AgentList, AgentListEvent, AgentStarted, MAX_AGENT_SESSIONS,
    session_tests::{Background, empty_list, shared, start},
};
use crate::{shell_data::Workplace, test_session::session};
use gpui::{AppContext, Context, Entity, TestAppContext};
use orin_agents::Provider;
use std::{cell::RefCell, path::PathBuf, rc::Rc};

/// A list with Claude installed, workers, and chats kept under `root`.
fn chat_list(root: &std::path::Path, cx: &mut TestAppContext) -> Entity<AgentList> {
    let shared = shared(Background::Working, cx);
    cx.new(|_| {
        let mut list = empty_list(&shared);
        list.set_chats_root(Some(root.to_path_buf()));
        list
    })
}

/// A chat in `folder` has started.
fn add_chat(list: &mut AgentList, folder: PathBuf, cx: &mut Context<AgentList>) {
    let started = AgentStarted {
        place: Workplace::Chat(folder),
        provider: Provider::Claude,
        result: Ok(session()),
    };
    list.agent_ready(started, cx);
}

/// Every event the list sends from now on.
fn heard(list: &Entity<AgentList>, cx: &mut TestAppContext) -> Rc<RefCell<Vec<AgentListEvent>>> {
    let events = Rc::new(RefCell::new(Vec::new()));
    let kept = events.clone();
    cx.update(|cx| {
        cx.subscribe(list, move |_, event, _| {
            kept.borrow_mut().push(event.clone())
        })
        .detach();
    });
    events
}

#[gpui::test]
fn unit_a_chat_needs_no_project_only_room_and_an_open_orin(cx: &mut TestAppContext) {
    let temp = tempfile::tempdir().unwrap();
    let list = chat_list(temp.path(), cx);
    list.update(cx, |list, cx| {
        let project = list.folder.take();
        assert_eq!(list.chat_block(cx), None, "no project is needed");
        assert!(list.launch_block(Provider::Claude, cx).is_some());
        list.set_folder(project);
        start(list, MAX_AGENT_SESSIONS, cx);
        let full = list.chat_block(cx).expect("the most sessions are open");
        assert!(full.contains("the most at once"), "{full}");
    });
}

#[gpui::test]
fn unit_a_chat_waits_while_orin_closes_and_needs_an_engine(cx: &mut TestAppContext) {
    let temp = tempfile::tempdir().unwrap();
    let list = chat_list(temp.path(), cx);
    list.update(cx, |list, cx| {
        list.shared.update(cx, |shared, _| shared.closing = true);
        assert_eq!(list.chat_block(cx).as_deref(), Some("Orin is closing"));
        list.shared.update(cx, |shared, _| shared.closing = false);
        list.providers.clear();
        assert_eq!(
            list.chat_block(cx).as_deref(),
            Some(crate::texts::launch::no_engine())
        );
    });
}

#[gpui::test]
fn integration_a_started_chat_is_listed_after_the_project_and_asks_for_its_window(
    cx: &mut TestAppContext,
) {
    let temp = tempfile::tempdir().unwrap();
    let list = chat_list(temp.path(), cx);
    let events = heard(&list, cx);
    let folder = temp.path().join("1");
    list.update(cx, |list, cx| {
        add_chat(list, folder.clone(), cx);
        start(list, 1, cx);
        assert_eq!(list.project_count(), 1, "the project's comes first");
        assert_eq!(list.chat_index(&folder), Some(1));
        assert_eq!(
            list.selected_session(cx),
            Some(0),
            "a chat is never shown here"
        );
        assert_eq!(list.default_name(1), "Chat 1");
    });
    let events = events.borrow();
    assert!(events.contains(&AgentListEvent::ChatStarted(folder)));
}

#[gpui::test]
fn integration_ending_a_chat_deletes_its_folder_and_closes_its_window(cx: &mut TestAppContext) {
    let temp = tempfile::tempdir().unwrap();
    let list = chat_list(temp.path(), cx);
    let folder = temp.path().join("1");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("left.txt"), b"by the engine").unwrap();
    list.update(cx, |list, cx| add_chat(list, folder.clone(), cx));
    let events = heard(&list, cx);
    list.update(cx, |list, cx| list.end_chat(&folder, cx));
    assert!(
        events
            .borrow()
            .contains(&AgentListEvent::ChatEnded(folder.clone()))
    );
    // The worker stops the engine, then deletes the folder.
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    while folder.exists() && std::time::Instant::now() < deadline {
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    assert!(!folder.exists(), "the chat's folder went with it");
    list.read_with(cx, |list, _| assert!(list.agents.is_empty()));
}

#[gpui::test]
fn regression_closing_the_project_leaves_its_chats_running(cx: &mut TestAppContext) {
    let temp = tempfile::tempdir().unwrap();
    let list = chat_list(temp.path(), cx);
    let folder = temp.path().join("1");
    list.update(cx, |list, cx| {
        start(list, 2, cx);
        add_chat(list, folder.clone(), cx);
        let stopped = list.detach();
        assert_eq!(stopped.len(), 2, "only the project's sessions stop");
        assert_eq!(list.chat_index(&folder), Some(0), "the chat stays");
        assert_eq!(list.selected_session(cx), None);
    });
}

#[gpui::test]
fn unit_a_chat_started_for_a_closed_project_folder_is_still_wanted(cx: &mut TestAppContext) {
    let temp = tempfile::tempdir().unwrap();
    let list = chat_list(temp.path(), cx);
    let folder = temp.path().join("1");
    list.update(cx, |list, cx| {
        list.set_folder(None);
        add_chat(list, folder.clone(), cx);
        assert_eq!(list.chat_index(&folder), Some(0));
    });
}
