/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/23 17:22:36.778380
+ Revised: 	2026/12/02 16:35:28.474534
*/

//! Sessions in the list: closing them, and choosing them from the keyboard.

use super::{AgentList, AgentListEvent, AgentListParts, AgentStarted, MAX_AGENT_SESSIONS};
use crate::{shared::Shared, shell_data::ShellFolder, test_session::session};
use gpui::{AppContext, Context, Entity, EntityId, TestAppContext};
use orin_agents::{Provider, ProviderStatus, accounts::Environment};
use orin_process::background::Workers;
use orin_settings::WorkspaceSettings;
use std::{cell::RefCell, path::PathBuf, rc::Rc};

/// Whether the list has background workers to stop sessions on.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Background {
    Working,
    Missing,
}

pub(super) fn shared(background: Background, cx: &mut TestAppContext) -> Entity<Shared> {
    let mut shared = Shared::new(WorkspaceSettings::default(), None);
    if background == Background::Working {
        shared.workers = Some(Workers::new(1, 4).expect("a worker starts"));
    }
    cx.new(|_| shared)
}

/// A list with an open project and Claude installed.
pub(super) fn empty_list(shared: &Entity<Shared>) -> AgentList {
    let installed = ProviderStatus {
        available: true,
        executable: None,
        error: None,
        package: None,
    };
    let mut list = AgentList::new(AgentListParts {
        shared: shared.clone(),
        controls: Default::default(),
        sender: crate::events::channel().0,
        providers: vec![(Provider::Claude, installed)],
        environment: Environment {
            path: None,
            home: None,
            gemini_api_key: false,
        },
    });
    list.set_folder(Some(ShellFolder {
        root: PathBuf::from("project"),
        generation: 1,
    }));
    list
}

/// Start `count` sessions; the last one is shown.
pub(super) fn start(list: &mut AgentList, count: usize, cx: &mut Context<AgentList>) {
    for _ in 0..count {
        let started = AgentStarted {
            place: crate::shell_data::Workplace::Project(crate::shell_data::ShellFolder {
                root: "project".into(),
                generation: 1,
            }),
            provider: Provider::Claude,
            result: Ok(session()),
        };
        list.agent_ready(started, cx);
    }
}

pub(super) fn list_of(
    count: usize,
    shared: &Entity<Shared>,
    cx: &mut TestAppContext,
) -> Entity<AgentList> {
    let list = cx.new(|_| empty_list(shared));
    list.update(cx, |list, cx| start(list, count, cx));
    list
}

/// The conversation shown beside the list.
fn shown(list: &Entity<AgentList>, cx: &mut TestAppContext) -> EntityId {
    list.update(cx, |list, cx| {
        let selected = list.selected_session(cx).expect("a session is shown");
        list.agents[selected].view.entity_id()
    })
}

#[gpui::test]
fn regression_closing_another_session_keeps_the_conversation_being_read(cx: &mut TestAppContext) {
    let shared = shared(Background::Working, cx);
    let list = list_of(3, &shared, cx);
    list.update(cx, |list, cx| list.select(1, cx));
    let reading = shown(&list, cx);
    list.update(cx, |list, cx| list.close(0, cx));
    assert_eq!(shown(&list, cx), reading);
    list.update(cx, |list, cx| list.close(1, cx));
    assert_eq!(shown(&list, cx), reading);
}

#[gpui::test]
fn regression_a_closed_session_is_announced_so_what_was_chosen_in_it_is_forgotten(
    cx: &mut TestAppContext,
) {
    let shared = shared(Background::Working, cx);
    let list = list_of(2, &shared, cx);
    let closed = Rc::new(RefCell::new(Vec::new()));
    let heard = closed.clone();
    cx.update(|cx| {
        cx.subscribe(&list, move |_, event, _| {
            if let AgentListEvent::Closed(session) = event {
                heard.borrow_mut().push(*session);
            }
        })
        .detach();
    });
    let first = list.update(cx, |list, cx| {
        let first = list.agents[0].view.entity_id();
        list.close(0, cx);
        first
    });
    assert_eq!(*closed.borrow(), [first]);
}

#[gpui::test]
fn regression_a_session_that_cannot_be_stopped_stays_listed(cx: &mut TestAppContext) {
    // It was taken off the list first, and then stopped on the UI thread.
    let shared = shared(Background::Missing, cx);
    let list = list_of(2, &shared, cx);
    list.update(cx, |list, cx| {
        list.close(0, cx);
        assert_eq!(list.agents.len(), 2);
    });
    shared.read_with(cx, |shared, _| assert!(shared.error.is_some()));
}

#[gpui::test]
fn regression_a_start_for_a_closed_project_is_stopped_without_workers_or_a_banner(
    cx: &mut TestAppContext,
) {
    // It was stopped on a thread of its own, but the banner said to close Orin and start it again.
    let shared = shared(Background::Missing, cx);
    let list = list_of(0, &shared, cx);
    list.update(cx, |list, cx| {
        list.set_folder(None);
        start(list, 1, cx);
        assert!(list.agents.is_empty());
    });
    shared.read_with(cx, |shared, _| assert_eq!(shared.error, None));
}

#[gpui::test]
fn regression_a_greyed_out_agent_says_why(cx: &mut TestAppContext) {
    // At the limit its button went grey and still said "Start a Claude Code session".
    let shared = shared(Background::Working, cx);
    let list = list_of(MAX_AGENT_SESSIONS, &shared, cx);
    list.update(cx, |list, cx| {
        let reason = list.launch_block(Provider::Claude, cx).unwrap_or_default();
        assert!(reason.contains("8 agents are open"), "{reason}");
        assert!(!list.can_launch(Provider::Claude, cx));
        list.close(0, cx);
        assert_eq!(list.launch_block(Provider::Claude, cx), None);
        list.set_folder(None);
        let reason = list.launch_block(Provider::Claude, cx).unwrap_or_default();
        assert_eq!(reason, "Open a project first");
    });
}

#[gpui::test]
fn regression_a_session_row_is_chosen_from_the_keyboard(cx: &mut TestAppContext) {
    let shared = shared(Background::Working, cx);
    let (list, cx) = cx.add_window_view(|_, _| empty_list(&shared));
    list.update(cx, |list, cx| {
        start(list, 2, cx);
        assert_eq!(list.selected_session(cx), Some(1));
        cx.notify();
    });
    cx.run_until_parked();
    cx.update(|window, _| window.focus_next());
    cx.simulate_keystrokes("enter");
    list.update(cx, |list, cx| {
        assert_eq!(list.selected_session(cx), Some(0), "the first row");
    });
}

#[gpui::test]
fn regression_an_unselected_rows_close_is_drawn_so_the_keyboard_can_reach_it(
    cx: &mut TestAppContext,
) {
    let shared = shared(Background::Working, cx);
    let (list, cx) = cx.add_window_view(|_, _| empty_list(&shared));
    list.update(cx, |list, cx| {
        start(list, 2, cx);
        cx.notify();
    });
    cx.run_until_parked();
    let drawn = list.read_with(cx, |list, _| {
        let controls = list.controls.borrow();
        (
            controls.contains_key("close-agent-0"),
            controls.contains_key("close-agent-1"),
        )
    });
    assert_eq!(
        drawn,
        (true, true),
        "transparent on the unselected row, not absent"
    );
}

#[gpui::test]
fn regression_a_start_that_failed_in_a_closed_folder_is_not_reported_in_the_next(
    cx: &mut TestAppContext,
) {
    let shared = shared(Background::Working, cx);
    let list = list_of(0, &shared, cx);
    list.update(cx, |list, cx| {
        list.set_folder(Some(ShellFolder {
            root: PathBuf::from("another"),
            generation: 2,
        }));
        list.launching = true;
        let failed = AgentStarted {
            place: crate::shell_data::Workplace::Project(crate::shell_data::ShellFolder {
                root: "project".into(),
                generation: 1,
            }),
            provider: Provider::Claude,
            result: Err(anyhow::anyhow!("not found")),
        };
        list.agent_ready(failed, cx);
        assert!(!list.launching);
    });
    shared.read_with(cx, |shared, _| assert_eq!(shared.error, None));
}
