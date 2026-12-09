/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/17 12:23:28.413794
+ Revised: 	2026/12/02 16:35:28.686104
*/

//! The agents as a component: where sessions start, stale results, and what the list asks for.

use super::{AgentList, AgentListEvent, AgentListParts, AgentStarted, ProjectLoad};
use crate::{
    shared::Shared,
    shell_data::{Menu, ShellFolder},
};
use gpui::{AppContext, Entity, TestAppContext};
use orin_agents::{Provider, ProviderStatus, accounts::Environment};
use orin_settings::WorkspaceSettings;
use std::{cell::RefCell, ffi::OsString, path::PathBuf, rc::Rc};

type Events = Rc<RefCell<Vec<AgentListEvent>>>;

/// The status of an agent whose tool was found.
fn installed() -> ProviderStatus {
    ProviderStatus {
        available: true,
        ..missing()
    }
}

/// The status of an agent whose tool is not installed.
fn missing() -> ProviderStatus {
    ProviderStatus {
        available: false,
        executable: None,
        error: None,
        package: None,
    }
}

fn environment(path: &str) -> Environment {
    Environment {
        path: Some(OsString::from(path)),
        home: None,
        gemini_api_key: false,
    }
}

fn list(cx: &mut TestAppContext) -> (Entity<AgentList>, Entity<Shared>, Events) {
    let shared = cx.new(|_| Shared::new(WorkspaceSettings::default(), None));
    let (sender, _receiver) = crate::events::channel();
    let providers = vec![
        (Provider::Claude, installed()),
        (Provider::Codex, missing()),
    ];
    let list = cx.new(|_| {
        AgentList::new(AgentListParts {
            shared: shared.clone(),
            controls: Default::default(),
            sender,
            providers,
            environment: environment("tools"),
        })
    });
    let events = Rc::new(RefCell::new(Vec::new()));
    let output = events.clone();
    cx.update(|cx| {
        cx.subscribe(&list, move |_, event, _| {
            output.borrow_mut().push(event.clone())
        })
        .detach()
    });
    (list, shared, events)
}

fn folder(generation: u64) -> ShellFolder {
    ShellFolder {
        root: PathBuf::from("project"),
        generation,
    }
}

#[gpui::test]
fn component_an_agent_starts_only_in_an_open_idle_project(cx: &mut TestAppContext) {
    let (list, _, _) = list(cx);
    list.update(cx, |list, cx| {
        assert!(!list.can_launch(Provider::Claude, cx), "no folder");
        list.set_folder(Some(folder(1)));
        assert!(list.can_launch(Provider::Claude, cx));
        assert!(!list.can_launch(Provider::Codex, cx), "not installed");
        list.set_loading(ProjectLoad::Loading);
        assert!(!list.can_launch(Provider::Claude, cx), "loading");
    });
}

#[gpui::test]
fn component_a_start_without_workers_is_reported_not_left_pending(cx: &mut TestAppContext) {
    let (list, shared, _) = list(cx);
    list.update(cx, |list, cx| {
        list.set_folder(Some(folder(1)));
        list.launch(Provider::Claude, cx);
        assert!(!list.launching);
    });
    shared.read_with(cx, |shared, _| {
        let error = shared.error.as_deref().unwrap_or_default();
        assert!(error.contains("background workers"), "{error}");
    });
}

#[gpui::test]
fn component_a_failed_start_shows_why_and_shows_no_tab(cx: &mut TestAppContext) {
    let (list, shared, events) = list(cx);
    list.update(cx, |list, cx| {
        list.set_folder(Some(folder(1)));
        list.launching = true;
        let started = AgentStarted {
            place: crate::shell_data::Workplace::Project(crate::shell_data::ShellFolder {
                root: "project".into(),
                generation: 1,
            }),
            provider: Provider::Claude,
            result: Err(anyhow::anyhow!("no node")),
        };
        list.agent_ready(started, cx);
        assert!(!list.launching);
        assert!(list.agents.is_empty());
    });
    shared.read_with(cx, |shared, _| {
        let error = shared.error.as_deref().unwrap_or_default();
        assert!(
            error.contains("Claude Code could not start: no node"),
            "{error}"
        );
    });
    assert!(events.borrow().is_empty());
}

#[gpui::test]
fn component_tools_found_on_an_older_path_are_ignored(cx: &mut TestAppContext) {
    let (list, _, _) = list(cx);
    list.update(cx, |list, cx| {
        let found = vec![(Provider::Codex, installed())];
        list.providers_found(Some(OsString::from("old")), found.clone(), cx);
        assert_eq!(list.providers.len(), 2, "stale search ignored");
        list.providers_found(Some(OsString::from("tools")), found, cx);
        assert_eq!(list.providers, vec![(Provider::Codex, installed())]);
    });
}

#[gpui::test]
fn component_sign_ins_checked_on_the_current_path_are_kept(cx: &mut TestAppContext) {
    let (list, _, _) = list(cx);
    list.update(cx, |list, cx| {
        list.accounts_checking = true;
        list.accounts_found(Some(OsString::from("tools")), Vec::new(), cx);
        assert!(!list.accounts_checking);
        assert_eq!(list.accounts.as_deref().map(<[_]>::len), Some(0));
        list.forget_accounts(cx);
        assert!(list.accounts.is_none());
    });
}

#[gpui::test]
fn regression_a_check_that_began_before_a_sign_in_is_not_kept(cx: &mut TestAppContext) {
    // It answered with the state before the sign-in, which then read "Not signed in" until
    // Check again was pressed.
    let (list, _, _) = list(cx);
    list.update(cx, |list, cx| {
        list.accounts_checking = true;
        list.forget_accounts(cx);
        list.accounts_found(Some(OsString::from("tools")), Vec::new(), cx);
        assert!(list.accounts.is_none(), "checked again instead");
    });
}

#[gpui::test]
fn component_the_test_agent_stands_in_for_the_engines_named_alone(cx: &mut TestAppContext) {
    let (list, _, _) = list(cx);
    list.update(cx, |list, _| {
        list.set_test_agent(PathBuf::from("fixture"), vec![Provider::Claude]);
        let claude = &list.providers[0].1;
        assert!(claude.available);
        assert_eq!(claude.executable.as_deref(), Some("fixture".as_ref()));
        assert!(!list.providers[1].1.available);
    });
}

#[gpui::test]
fn component_selection_stays_on_a_running_session(cx: &mut TestAppContext) {
    let (list, shared, _) = list(cx);
    shared.update(cx, |shared, _| shared.settings.active_session = 3);
    list.update(cx, |list, cx| assert_eq!(list.selected_session(cx), None));
    let detached = list.update(cx, |list, _| list.detach());
    assert!(detached.is_empty());
    list.update(cx, |list, _| list.set_open_menu(Some(Menu::Account)));
    list.read_with(cx, |list, _| {
        assert_eq!(list.open_menu, Some(Menu::Account))
    });
}
