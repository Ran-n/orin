/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/01 03:18:52.175109
+ Revised: 	2026/12/27 04:03:58.163301
*/

//! Choosing another engine's model after the first message: the conversation starts moving in its
//! own tab, waits while a turn runs, and stays where it was, saying why with Retry, when the other
//! engine fails; quitting and closing end the engine it was moving to.

use super::*;
use crate::{
    agent_list::{
        AgentStarted, OptionChoice,
        models::tests::speak,
        test_lists::{add_session, list_with, models, ready, sign_in},
    },
    test_session::session,
};
use gpui::{Entity, TestAppContext};
use orin_agents::AgentStatus;
use std::time::{Duration, Instant};

/// Two Claude sessions, the first spoken to; Codex signed in, its models cached.
fn conversation(cx: &mut TestAppContext) -> Entity<AgentList> {
    let list = list_with(&[Provider::Claude, Provider::Codex], cx);
    list.update(cx, |list, _| {
        sign_in(list, &[Provider::Claude, Provider::Codex]);
        list.models
            .cache
            .record(Provider::Codex, &models(&["gpt", "mini"]));
    });
    for _ in 0..2 {
        let session = ready(Provider::Claude, models(&["opus"]));
        add_session(&list, Provider::Claude, session, cx);
    }
    speak(&list, cx);
    list
}

fn choose_mini(list: &Entity<AgentList>, cx: &mut TestAppContext) {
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

fn codex_started(result: anyhow::Result<AgentSession>) -> AgentStarted {
    AgentStarted {
        place: crate::shell_data::Workplace::Project(crate::shell_data::ShellFolder {
            root: "project".into(),
            generation: 1,
        }),
        provider: Provider::Codex,
        result,
    }
}

fn mini() -> SwitchTarget {
    SwitchTarget {
        engine: Provider::Codex,
        option: "model".into(),
        value: "mini".into(),
        model_name: "MINI".into(),
    }
}

#[gpui::test]
fn unit_the_conversation_starts_moving_in_its_own_tab(cx: &mut TestAppContext) {
    let list = conversation(cx);
    choose_mini(&list, cx);
    list.update(cx, |list, cx| {
        assert!(list.launching, "the other engine starts");
        let view = list.agents[0].view.read(cx);
        assert_eq!(
            view.switching_to(),
            Some(&mini()),
            "named as the picker lists it"
        );
        assert_eq!(mini().label(), "MINI · ChatGPT");
        list.agent_ready(codex_started(Ok(session())), cx);
        assert_eq!(list.agents.len(), 2, "no tab is added");
        let tab = &list.agents[0];
        assert_eq!(
            tab.provider,
            Provider::Claude,
            "the old session goes on meanwhile"
        );
        assert!(tab.switch.is_some());
        assert_eq!(
            list.sessions().len(),
            3,
            "quitting ends the engine it moves to"
        );
    });
}

#[gpui::test]
fn unit_while_a_turn_runs_the_conversation_stays(cx: &mut TestAppContext) {
    let list = conversation(cx);
    list.update(cx, |list, cx| {
        let view = list.agents[0].view.clone();
        view.update(cx, |view, _| view.snapshot.status = AgentStatus::Working);
    });
    choose_mini(&list, cx);
    list.read_with(cx, |list, cx| {
        assert!(!list.launching);
        assert_eq!(list.error(cx), Some(crate::texts::launch::wait_for_agent()));
    });
}

#[gpui::test]
fn unit_a_second_choice_waits_for_the_switch_under_way(cx: &mut TestAppContext) {
    let list = conversation(cx);
    choose_mini(&list, cx);
    list.update(cx, |list, cx| {
        list.agent_ready(codex_started(Ok(session())), cx);
    });
    choose_mini(&list, cx);
    list.read_with(cx, |list, cx| {
        assert_eq!(
            list.error(cx),
            Some(crate::texts::launch::switch_under_way())
        );
    });
}

#[gpui::test]
fn unit_an_engine_that_fails_to_start_leaves_the_conversation_with_retry(cx: &mut TestAppContext) {
    let list = conversation(cx);
    choose_mini(&list, cx);
    list.update(cx, |list, cx| {
        list.agent_ready(codex_started(Err(anyhow::anyhow!("no node"))), cx);
        assert_eq!(
            list.error(cx),
            None,
            "the conversation says it, not the banner"
        );
        let view = list.agents[0].view.read(cx);
        let reason = view.switch_failure().unwrap_or_default();
        assert!(reason.contains("Codex could not start"), "{reason}");
        assert_eq!(view.switching_to(), None);
        assert_eq!(list.agents[0].provider, Provider::Claude);
    });
    let view = list.read_with(cx, |list, _| list.agents[0].view.clone());
    view.update(cx, |view, cx| view.retry_switch(cx));
    list.read_with(cx, |list, cx| {
        assert!(list.launching, "Retry starts the engine again");
        assert_eq!(list.agents[0].view.read(cx).switching_to(), Some(&mini()));
    });
}

#[gpui::test]
fn unit_an_engine_that_ends_before_it_is_ready_is_reported_and_dropped(cx: &mut TestAppContext) {
    let list = conversation(cx);
    choose_mini(&list, cx);
    // The test program's session ends at once, as an engine that can't run does.
    list.update(cx, |list, cx| {
        list.agent_ready(codex_started(Ok(session())), cx)
    });
    let deadline = Instant::now() + Duration::from_secs(20);
    loop {
        let failed = list.update(cx, |list, cx| {
            list.step_switches(cx);
            list.agents[0].switch.is_none()
        });
        if failed {
            break;
        }
        assert!(Instant::now() < deadline, "the switch never failed");
        std::thread::sleep(Duration::from_millis(20));
    }
    list.read_with(cx, |list, cx| {
        let reason = list.agents[0]
            .view
            .read(cx)
            .switch_failure()
            .unwrap_or_default();
        assert!(reason.contains("could not start"), "{reason}");
        assert_eq!(list.agents[0].provider, Provider::Claude);
        assert_eq!(list.sessions().len(), 2);
    });
}

#[gpui::test]
fn unit_closing_the_conversation_ends_the_engine_it_moved_to(cx: &mut TestAppContext) {
    let list = conversation(cx);
    choose_mini(&list, cx);
    list.update(cx, |list, cx| {
        list.agent_ready(codex_started(Ok(session())), cx);
        list.close(0, cx);
        assert_eq!(list.agents.len(), 1);
        assert_eq!(list.sessions().len(), 1, "the moving engine went with it");
    });
}
