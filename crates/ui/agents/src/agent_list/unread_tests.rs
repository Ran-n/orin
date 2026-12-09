/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 16:35:20.701689
+ Revised: 	2026/12/02 16:35:20.701689
*/

//! Unread marks on the list: a turn ending in a session not shown marks it, showing it reads it,
//! and Mark as unread on the shown session lasts until another is shown and it comes back.

use super::{
    AgentList,
    session_tests::{Background, list_of, shared},
};
use gpui::{Entity, TestAppContext};
use orin_agents::AgentStatus;

fn set_status(
    list: &Entity<AgentList>,
    index: usize,
    status: AgentStatus,
    cx: &mut TestAppContext,
) {
    list.update(cx, |list, cx| {
        list.agents[index]
            .view
            .update(cx, |view, _| view.snapshot.status = status);
        list.follow_unread(cx);
    });
}

fn unread(list: &Entity<AgentList>, index: usize, cx: &mut TestAppContext) -> bool {
    list.read_with(cx, |list, _| list.is_unread(index))
}

#[gpui::test]
fn component_a_turn_ending_out_of_sight_is_unread_until_shown(cx: &mut TestAppContext) {
    let shared = shared(Background::Working, cx);
    let list = list_of(2, &shared, cx);
    list.update(cx, |list, cx| list.select(1, cx));
    set_status(&list, 0, AgentStatus::Working, cx);
    set_status(&list, 1, AgentStatus::Working, cx);
    set_status(&list, 0, AgentStatus::Ready, cx);
    set_status(&list, 1, AgentStatus::Ready, cx);
    assert!(unread(&list, 0, cx), "it ended while the other was shown");
    assert!(!unread(&list, 1, cx), "the shown one was seen");
    list.update(cx, |list, cx| list.select(0, cx));
    assert!(!unread(&list, 0, cx), "showing it reads it");
}

#[gpui::test]
fn component_a_question_out_of_sight_is_unread(cx: &mut TestAppContext) {
    let shared = shared(Background::Working, cx);
    let list = list_of(2, &shared, cx);
    list.update(cx, |list, cx| list.select(1, cx));
    set_status(&list, 0, AgentStatus::Working, cx);
    set_status(&list, 0, AgentStatus::WaitingPermission, cx);
    assert!(unread(&list, 0, cx));
}

#[gpui::test]
fn component_marked_unread_while_shown_lasts_until_shown_again(cx: &mut TestAppContext) {
    let shared = shared(Background::Working, cx);
    let list = list_of(2, &shared, cx);
    list.update(cx, |list, cx| {
        list.select(1, cx);
        list.mark_unread(1, cx);
        list.follow_unread(cx);
        list.select(1, cx);
    });
    assert!(unread(&list, 1, cx), "still shown: still unread");
    list.update(cx, |list, cx| {
        list.select(0, cx);
        list.select(1, cx);
    });
    assert!(!unread(&list, 1, cx), "shown again: read");
}

#[gpui::test]
fn component_a_closed_sessions_mark_goes_with_it(cx: &mut TestAppContext) {
    let shared = shared(Background::Working, cx);
    let list = list_of(2, &shared, cx);
    list.update(cx, |list, cx| {
        list.select(1, cx);
        list.mark_unread(0, cx);
        list.close(0, cx);
        list.follow_unread(cx);
    });
    assert!(
        !unread(&list, 0, cx),
        "the session left in its place isn't unread"
    );
}
