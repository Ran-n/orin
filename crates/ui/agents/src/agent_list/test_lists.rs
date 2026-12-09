/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/01 01:20:05.351825
+ Revised: 	2026/12/02 16:35:28.651748
*/

//! Lists for the tests of Orin's engines: which engines are installed and signed in, and sessions
//! whose state a test sets.

use super::{
    AgentList, AgentListParts, AgentStarted,
    session_tests::{Background, shared},
};
use crate::{shell_data::ShellFolder, test_session::session};
use gpui::{AppContext, Entity, TestAppContext};
use orin_agents::{
    AgentSnapshot, AgentStatus, ConfigChoice, ConfigOption, Provider, ProviderStatus,
    accounts::{Account, Environment, SignIn},
};
use std::path::PathBuf;

/// A list with an open project, workers, and the engines in `installed` found.
pub(super) fn list_with(installed: &[Provider], cx: &mut TestAppContext) -> Entity<AgentList> {
    let shared = shared(Background::Working, cx);
    let providers = Provider::ALL
        .into_iter()
        .map(|provider| {
            let status = ProviderStatus {
                available: installed.contains(&provider),
                ..missing()
            };
            (provider, status)
        })
        .collect();
    cx.new(|_| {
        let mut list = AgentList::new(AgentListParts {
            shared,
            controls: Default::default(),
            sender: crate::events::channel().0,
            providers,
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
    })
}

/// An engine whose tool isn't found.
fn missing() -> ProviderStatus {
    ProviderStatus {
        available: false,
        executable: None,
        error: None,
        package: None,
    }
}

/// The sign-ins as checked: each engine in `signed_in` signed in, the others signed out.
pub(super) fn sign_in(list: &mut AgentList, signed_in: &[Provider]) {
    let accounts = Provider::ALL.map(|provider| Account {
        provider,
        cli: None,
        sign_in: if signed_in.contains(&provider) {
            SignIn::SignedIn(None)
        } else {
            SignIn::SignedOut
        },
    });
    list.accounts = Some(accounts.into());
}

/// A model option offering `values`, the first chosen.
pub(super) fn models(values: &[&str]) -> ConfigOption {
    ConfigOption {
        id: "model".into(),
        name: "Model".into(),
        category: Some("model".into()),
        current: values[0].into(),
        choices: values
            .iter()
            .map(|value| ConfigChoice {
                value: (*value).into(),
                name: value.to_uppercase(),
                description: None,
            })
            .collect(),
        legacy_model: false,
    }
}

/// A session on `provider` is added and shown, its state then set to `snapshot`.
pub(super) fn add_session(
    list: &Entity<AgentList>,
    provider: Provider,
    snapshot: AgentSnapshot,
    cx: &mut TestAppContext,
) {
    list.update(cx, |list, cx| {
        let started = AgentStarted {
            place: crate::shell_data::Workplace::Project(crate::shell_data::ShellFolder {
                root: "project".into(),
                generation: 1,
            }),
            provider,
            result: Ok(session()),
        };
        list.agent_ready(started, cx);
        let view = list.agents.last().expect("added").view.clone();
        view.update(cx, |view, _| view.snapshot = snapshot);
    });
}

/// A ready session on `provider` offering `models`, nothing said yet.
pub(super) fn ready(provider: Provider, models: ConfigOption) -> AgentSnapshot {
    let mut snapshot = AgentSnapshot::new(provider);
    snapshot.status = AgentStatus::Ready;
    snapshot.config_options = vec![models];
    snapshot
}
