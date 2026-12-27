/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/01 01:20:05.397460
+ Revised: 	2026/12/27 04:03:59.538555
*/

//! The model picker's groups: every engine in order, its models from the session or the cache,
//! and which of them can be chosen.

use super::*;
use crate::agent_list::test_lists::{add_session, list_with, models, ready, sign_in};
use gpui::{Entity, TestAppContext};
use orin_agents::{AgentMessage, AgentStatus, MessageRole};
use std::sync::Arc;

fn groups(list: &Entity<AgentList>, cx: &mut TestAppContext) -> Vec<EngineModels> {
    list.read_with(cx, |list, cx| list.engine_models(0, cx))
}

/// Claude runs the session; Codex is signed in and cached; Gemini isn't installed.
fn picker(cx: &mut TestAppContext) -> Entity<AgentList> {
    let list = list_with(&[Provider::Claude, Provider::Codex], cx);
    list.update(cx, |list, _| {
        sign_in(list, &[Provider::Claude, Provider::Codex]);
        list.models
            .cache
            .record(Provider::Codex, &models(&["gpt", "mini"]));
    });
    let session = ready(Provider::Claude, models(&["opus"]));
    add_session(&list, Provider::Claude, session, cx);
    list
}

/// The user has sent the first session a message.
pub(in crate::agent_list) fn speak(list: &Entity<AgentList>, cx: &mut TestAppContext) {
    list.update(cx, |list, cx| {
        let view = list.agents[0].view.clone();
        view.update(cx, |view, _| {
            let said = AgentMessage::new(MessageRole::User, "Fix the build");
            view.snapshot.messages.push(Arc::new(said));
        });
    });
}

#[gpui::test]
fn unit_every_engine_is_a_group_in_order_with_its_models(cx: &mut TestAppContext) {
    let list = picker(cx);
    let groups = groups(&list, cx);
    let order: Vec<_> = groups.iter().map(|group| group.provider).collect();
    assert_eq!(order, Provider::ALL);
    assert_eq!(
        groups[0].models,
        Some(models(&["opus"])),
        "the session's own"
    );
    assert_eq!(groups[0].choice, ModelChoice::InSession);
    assert_eq!(
        groups[1].models,
        Some(models(&["gpt", "mini"])),
        "from the cache"
    );
    assert_eq!(groups[1].choice, ModelChoice::Restart);
    assert_eq!(groups[1].unavailable, None);
    let gemini = groups[2]
        .unavailable
        .clone()
        .map(|why| why.reason)
        .unwrap_or_default();
    assert!(gemini.starts_with("Gemini CLI isn't installed"), "{gemini}");
    assert_eq!(
        groups[2].unavailable.as_ref().map(|why| why.status),
        Some(texts::not_installed())
    );
    assert_eq!(groups[2].models, None);
}

#[gpui::test]
fn unit_a_signed_out_engine_lists_nothing_and_says_where_to_sign_in(cx: &mut TestAppContext) {
    let list = picker(cx);
    list.update(cx, |list, _| sign_in(list, &[Provider::Claude]));
    let codex = &groups(&list, cx)[1];
    assert_eq!(codex.models, None, "its cached models aren't offered");
    let unavailable = codex.unavailable.as_ref();
    assert_eq!(
        unavailable.map(|why| why.status),
        Some(crate::texts::accounts::not_signed_in())
    );
    assert_eq!(
        unavailable.map(|why| why.reason.as_str()),
        Some("Sign in to Codex in Settings › Accounts")
    );
}

#[gpui::test]
fn unit_a_ready_engine_not_read_yet_says_so_and_why_a_read_failed(cx: &mut TestAppContext) {
    let list = picker(cx);
    list.update(cx, |list, _| list.models.cache = ModelCache::default());
    let codex = groups(&list, cx)[1].unavailable.clone();
    assert_eq!(
        codex,
        Some(Unavailable {
            status: texts::reading_models(),
            reason: "Orin is reading ChatGPT's models".to_owned(),
        })
    );
    list.update(cx, |list, cx| {
        let failed = Err(anyhow::anyhow!("npx is missing"));
        list.models_probed(Provider::Codex, failed, cx)
    });
    let codex = groups(&list, cx)[1].unavailable.clone();
    assert_eq!(
        codex,
        Some(Unavailable {
            status: texts::models_unread(),
            reason: "Orin couldn't read ChatGPT's models: npx is missing".to_owned(),
        })
    );
    list.update(cx, |list, cx| {
        list.models_probed(Provider::Codex, Ok(models(&["gpt"])), cx)
    });
    assert_eq!(groups(&list, cx)[1].models, Some(models(&["gpt"])));
}

#[gpui::test]
fn unit_after_the_first_message_other_engines_carry_the_conversation_over(cx: &mut TestAppContext) {
    let list = picker(cx);
    speak(&list, cx);
    let groups = groups(&list, cx);
    assert_eq!(groups[0].choice, ModelChoice::InSession);
    assert_eq!(groups[1].choice, ModelChoice::CarryOver);
}

#[gpui::test]
fn unit_while_working_or_asking_other_engines_wait(cx: &mut TestAppContext) {
    let list = picker(cx);
    speak(&list, cx);
    for status in [AgentStatus::Working, AgentStatus::WaitingPermission] {
        list.update(cx, |list, cx| {
            let view = list.agents[0].view.clone();
            view.update(cx, |view, _| view.snapshot.status = status);
        });
        let waiting = ModelChoice::Blocked(texts::wait_for_agent().to_owned());
        assert_eq!(groups(&list, cx)[1].choice, waiting, "{status:?}");
    }
}

#[gpui::test]
fn unit_a_sessions_models_are_kept_in_the_cache(cx: &mut TestAppContext) {
    let list = picker(cx);
    list.update(cx, |list, cx| {
        assert_eq!(list.cached_models(Provider::Claude), None);
        list.note_session_models(cx);
        assert_eq!(
            list.cached_models(Provider::Claude),
            Some(&models(&["opus"]))
        );
    });
}

#[gpui::test]
fn unit_signed_in_engines_the_cache_lacks_are_probed_once(cx: &mut TestAppContext) {
    let list = picker(cx);
    list.update(cx, |list, cx| {
        list.models
            .cache
            .record(Provider::Claude, &models(&["opus"]));
        assert!(!list.needs_probe(Provider::Codex), "cached");
        list.models.cache = ModelCache::default();
        assert!(list.needs_probe(Provider::Claude));
        assert!(!list.needs_probe(Provider::Gemini), "not installed");
        list.probe_unknown_models(cx);
        assert!(
            list.models.probed.is_empty(),
            "nothing before the launch's look"
        );
        list.models.probed = vec![Provider::Claude];
        assert!(!list.needs_probe(Provider::Claude), "once a run");
    });
}
