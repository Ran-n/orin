/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 16:35:20.562922
+ Revised: 	2026/12/02 16:35:20.562922
*/

//! Resolve with agent in the list: the message goes to the selected session's queue, leaving its
//! box alone; with no session, one starts and gets the message once it is there.

use super::{
    AgentList,
    session_tests::{Background, empty_list, shared, start},
};
use gpui::{AppContext, Entity, TestAppContext};
use orin_agents::Provider;

fn queued(list: &Entity<AgentList>, index: usize, cx: &mut TestAppContext) -> Vec<String> {
    list.read_with(cx, |list, cx| {
        let view = list.agents[index].view.read(cx);
        view.queue
            .messages()
            .map(|draft| draft.text.clone())
            .collect()
    })
}

#[gpui::test]
fn component_the_message_waits_in_the_selected_sessions_queue(cx: &mut TestAppContext) {
    let shared = shared(Background::Working, cx);
    let list = cx.new(|_| empty_list(&shared));
    list.update(cx, |list, cx| start(list, 1, cx));
    let typed = list.update(cx, |list, cx| {
        let view = list.agents[0].view.clone();
        view.update(cx, |view, cx| {
            view.composer
                .update(cx, |field, cx| field.replace(0..0, "my own words", cx))
        });
        list.send_to_agent("Resolve these".into(), cx);
        view.read(cx).draft(cx).text
    });
    assert_eq!(
        queued(&list, 0, cx),
        ["Resolve these"],
        "the agent is starting, so it waits"
    );
    assert_eq!(typed, "my own words", "the box keeps what the user typed");
}

#[gpui::test]
fn component_with_no_session_one_starts_and_gets_the_message(cx: &mut TestAppContext) {
    let shared = shared(Background::Working, cx);
    let list = cx.new(|_| empty_list(&shared));
    list.update(cx, |list, cx| {
        list.send_to_agent("Resolve these".into(), cx);
        assert!(list.launching, "a session is starting");
        assert!(list.held_message.is_some());
        start(list, 1, cx);
        assert!(list.held_message.is_none(), "the new session took it");
    });
    assert_eq!(queued(&list, 0, cx), ["Resolve these"]);
}

#[gpui::test]
fn component_a_session_of_another_agent_does_not_take_the_message(cx: &mut TestAppContext) {
    let shared = shared(Background::Working, cx);
    let list = cx.new(|_| empty_list(&shared));
    list.update(cx, |list, cx| {
        list.held_message = Some((Provider::Codex, "for codex".into()));
        start(list, 1, cx);
        assert!(list.held_message.is_some(), "a Claude session isn't Codex");
    });
    assert!(queued(&list, 0, cx).is_empty());
}
