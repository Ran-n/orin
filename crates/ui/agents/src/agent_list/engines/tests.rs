/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/01 01:20:05.374556
+ Revised: 	2026/12/27 04:03:58.923884
*/

//! Which engine an Orin session starts on, why Orin can't start, and what its sessions are called.

use super::*;
use crate::agent_list::test_lists::{list_with, models, ready, sign_in};
use crate::texts::{accounts, launch};
use gpui::{Entity, TestAppContext};

fn remember(list: &Entity<AgentList>, engine: &str, cx: &mut TestAppContext) {
    list.update(cx, |list, cx| {
        list.edit_settings(cx, |settings| settings.selected_provider = engine.into())
    });
}

fn engine(list: &Entity<AgentList>, cx: &mut TestAppContext) -> Option<Provider> {
    list.read_with(cx, |list, cx| list.orin_engine(cx))
}

#[gpui::test]
fn unit_orin_starts_on_the_engine_of_the_last_model_chosen(cx: &mut TestAppContext) {
    let list = list_with(&Provider::ALL, cx);
    remember(&list, "gemini", cx);
    assert_eq!(engine(&list, cx), Some(Provider::Gemini));
    remember(&list, "codex", cx);
    assert_eq!(engine(&list, cx), Some(Provider::Codex));
}

#[gpui::test]
fn unit_without_that_engine_orin_starts_on_the_first_ready_one(cx: &mut TestAppContext) {
    let list = list_with(&[Provider::Codex, Provider::Gemini], cx);
    remember(&list, "claude", cx);
    assert_eq!(engine(&list, cx), Some(Provider::Codex), "not installed");
    list.update(cx, |list, _| sign_in(list, &[Provider::Gemini]));
    assert_eq!(
        engine(&list, cx),
        Some(Provider::Gemini),
        "Codex is signed out"
    );
    list.update(cx, |list, _| sign_in(list, &[]));
    assert_eq!(
        engine(&list, cx),
        Some(Provider::Codex),
        "signed out everywhere: the first installed asks to sign in"
    );
}

#[gpui::test]
fn unit_orin_says_why_it_cannot_start(cx: &mut TestAppContext) {
    let none = list_with(&[], cx);
    none.read_with(cx, |list, cx| {
        assert_eq!(list.orin_block(cx).as_deref(), Some(launch::no_engine()));
    });
    let list = list_with(&[Provider::Claude], cx);
    list.update(cx, |list, cx| {
        assert_eq!(list.orin_block(cx), None);
        list.set_folder(None);
        assert_eq!(list.orin_block(cx).as_deref(), Some("Open a project first"));
    });
}

#[gpui::test]
fn regression_nothing_starts_while_the_sign_ins_are_checked(cx: &mut TestAppContext) {
    // A fresh settings file remembers Codex: a start before the check answered took it while
    // only Claude Code was signed in.
    let list = list_with(&[Provider::Claude, Provider::Codex], cx);
    list.update(cx, |list, cx| {
        list.accounts = None;
        list.accounts_checking = true;
        assert_eq!(
            list.orin_block(cx).as_deref(),
            Some(launch::checking_sign_ins())
        );
        // A session restored or reopened names its engine, so it starts while the check runs.
        assert_eq!(list.launch_block(Provider::Codex, cx), None);
        assert_ne!(
            list.chat_block(cx).as_deref(),
            Some(launch::checking_sign_ins())
        );
        list.accounts_checking = false;
        sign_in(list, &[Provider::Claude]);
        assert_eq!(list.orin_block(cx), None);
        assert_eq!(list.orin_engine(cx), Some(Provider::Claude));
    });
}

#[gpui::test]
fn unit_the_test_agent_starts_while_the_sign_ins_are_checked(cx: &mut TestAppContext) {
    let list = list_with(&[], cx);
    list.update(cx, |list, cx| {
        list.set_test_agent("fixture".into(), vec![Provider::Claude]);
        list.accounts = None;
        list.accounts_checking = true;
        assert_eq!(list.orin_block(cx), None);
    });
}

#[gpui::test]
fn unit_an_engine_signed_out_or_missing_says_how_to_use_it(cx: &mut TestAppContext) {
    let list = list_with(&[Provider::Claude, Provider::Codex], cx);
    list.update(cx, |list, _| {
        sign_in(list, &[Provider::Claude]);
        assert_eq!(list.engine_state(Provider::Claude), EngineState::Ready);
        let EngineState::Unavailable(codex) = list.engine_state(Provider::Codex) else {
            panic!("Codex is signed out");
        };
        assert_eq!(codex.status, accounts::not_signed_in());
        assert_eq!(codex.reason, "Sign in to Codex in Settings › Accounts");
        let EngineState::Unavailable(gemini) = list.engine_state(Provider::Gemini) else {
            panic!("Gemini CLI isn't installed");
        };
        assert_eq!(gemini.status, launch::not_installed());
        let reason = &gemini.reason;
        assert!(reason.starts_with("Gemini CLI isn't installed"), "{reason}");
    });
}

#[gpui::test]
fn unit_an_engine_whose_command_is_missing_reads_not_installed(cx: &mut TestAppContext) {
    let list = list_with(&[Provider::Claude, Provider::Codex], cx);
    list.update(cx, |list, _| {
        sign_in(list, &[Provider::Claude]);
        if let Some(accounts) = list.accounts.as_mut() {
            accounts[1].sign_in = SignIn::NoCli;
        }
        let EngineState::Unavailable(codex) = list.engine_state(Provider::Codex) else {
            panic!("Codex has no command to sign in with");
        };
        assert_eq!(codex.status, launch::not_installed());
        assert_eq!(codex.reason, "Sign in to Codex in Settings › Accounts");
    });
}

#[gpui::test]
fn unit_the_test_agent_needs_no_sign_in_for_the_engines_it_speaks_for(cx: &mut TestAppContext) {
    let list = list_with(&[], cx);
    list.update(cx, |list, _| {
        list.set_test_agent("fixture".into(), vec![Provider::Claude, Provider::Codex]);
        sign_in(list, &[]);
        assert_eq!(list.engine_state(Provider::Codex), EngineState::Ready);
        assert_ne!(list.engine_state(Provider::Gemini), EngineState::Ready);
    });
}

#[test]
fn unit_a_session_is_named_orin_and_labelled_with_its_model() {
    let mut snapshot = ready(Provider::Claude, models(&["opus", "sonnet"]));
    assert_eq!(
        model_name(&snapshot).as_deref(),
        Some("OPUS"),
        "beside the title, without \"Orin\""
    );
    snapshot.config_options.clear();
    assert_eq!(model_name(&snapshot), None, "before the engine says");
    assert_eq!(session_name(1), "Orin 2");
}
