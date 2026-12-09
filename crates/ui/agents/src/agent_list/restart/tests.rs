/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/01 01:20:05.420337
+ Revised: 	2026/12/02 16:35:28.364239
*/

//! Choosing another engine's model before the first message starts the session there, in place,
//! with the model; a failed start keeps the old one; after the first message the conversation
//! moves instead (`carry/tests.rs`).

use super::*;
use crate::{
    agent_list::{
        AgentStarted,
        models::tests::speak,
        test_lists::{add_session, list_with, models, ready, sign_in},
    },
    test_session::session,
};
use gpui::{Entity, TestAppContext};

fn choose_codex(list: &Entity<AgentList>, cx: &mut TestAppContext) {
    list.update(cx, |list, cx| {
        let choice = OptionChoice {
            option: "model",
            value: "mini",
        };
        let model = EngineModel {
            engine: Provider::Codex,
            choice,
        };
        list.switch_engine(0, model, cx);
    });
}

fn started(result: anyhow::Result<orin_agents::AgentSession>) -> AgentStarted {
    AgentStarted {
        place: crate::shell_data::Workplace::Project(crate::shell_data::ShellFolder {
            root: "project".into(),
            generation: 1,
        }),
        provider: Provider::Codex,
        result,
    }
}

/// Two Claude sessions, nothing said in either; Codex signed in beside it.
fn two_sessions(cx: &mut TestAppContext) -> Entity<AgentList> {
    let list = list_with(&[Provider::Claude, Provider::Codex], cx);
    list.update(cx, |list, _| {
        sign_in(list, &[Provider::Claude, Provider::Codex])
    });
    for _ in 0..2 {
        let session = ready(Provider::Claude, models(&["opus"]));
        add_session(&list, Provider::Claude, session, cx);
    }
    list
}

#[gpui::test]
fn unit_an_empty_session_starts_again_on_the_other_engine_in_its_place(cx: &mut TestAppContext) {
    let list = two_sessions(cx);
    let (first, second) = list.read_with(cx, |list, _| {
        let id = |index: usize| list.agents[index].view.entity_id();
        (id(0), id(1))
    });
    choose_codex(&list, cx);
    list.update(cx, |list, cx| {
        assert!(list.launching, "the new session is starting");
        assert_eq!(list.agents.len(), 2, "the old one stays until then");
        list.agent_ready(started(Ok(session())), cx);
        assert_eq!(list.agents.len(), 2);
        let tab = &list.agents[0];
        assert_eq!(tab.provider, Provider::Codex);
        assert_ne!(tab.view.entity_id(), first, "a new session");
        assert_eq!(
            list.agents[1].view.entity_id(),
            second,
            "the other is left alone"
        );
        let wanted = Remembered {
            option: "model".into(),
            value: "mini".into(),
        };
        assert!(tab.preferences.is_wanted(&wanted), "sent once it is ready");
        assert_eq!(list.selected_session(cx), Some(0));
        assert_eq!(list.settings(cx).selected_provider, "codex");
    });
}

#[gpui::test]
fn unit_a_failed_start_keeps_the_old_session(cx: &mut TestAppContext) {
    let list = two_sessions(cx);
    choose_codex(&list, cx);
    list.update(cx, |list, cx| {
        list.agent_ready(started(Err(anyhow::anyhow!("no node"))), cx);
        assert_eq!(list.agents.len(), 2);
        assert_eq!(list.agents[0].provider, Provider::Claude);
        assert!(list.replacement.is_none());
        let error = list.error(cx).unwrap_or_default();
        assert!(error.contains("Codex could not start"), "{error}");
    });
}

#[gpui::test]
fn unit_after_the_first_message_the_session_does_not_restart(cx: &mut TestAppContext) {
    let list = two_sessions(cx);
    speak(&list, cx);
    choose_codex(&list, cx);
    list.update(cx, |list, cx| {
        assert!(list.launching, "the other engine starts");
        list.agent_ready(started(Ok(session())), cx);
        assert_eq!(list.agents.len(), 2, "no session is added or replaced");
        assert_eq!(list.agents[0].provider, Provider::Claude);
        assert!(list.agents[0].switch.is_some(), "the conversation moves");
    });
}

#[gpui::test]
fn unit_a_message_sent_while_the_other_engine_starts_keeps_both_sessions(cx: &mut TestAppContext) {
    let list = two_sessions(cx);
    choose_codex(&list, cx);
    speak(&list, cx);
    list.update(cx, |list, cx| {
        list.agent_ready(started(Ok(session())), cx);
        assert_eq!(
            list.agents.len(),
            3,
            "the conversation stays; the new one is added"
        );
        assert_eq!(list.agents[0].provider, Provider::Claude);
        assert_eq!(list.agents[2].provider, Provider::Codex);
    });
}
