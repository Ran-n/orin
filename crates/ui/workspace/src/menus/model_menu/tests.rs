/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/01 01:20:05.466136
+ Revised: 	2026/12/27 04:09:34.956394
*/

//! The model menu: a heading per engine in order, under the names people know, greyed with its
//! status under it and the reason on hover when the engine can't be used; the current model
//! ticked; another engine's model offered once the conversation has begun, greyed while a turn
//! runs.

use super::super::entry::Entry;
use crate::{
    agent_list::{AgentStarted, wait_for_agent},
    controls::Availability,
    menus::entry::Check,
    workspace::{Workspace, render_tests::open},
};
use gpui::{Entity, TestAppContext, VisualTestContext};
use orin_agents::{
    AgentMessage, AgentSession, AgentStatus, ConfigChoice, ConfigOption, MessageRole, ModelCache,
    Provider, ProviderStatus,
    accounts::{Account, SignIn},
};
use orin_settings::WorkspaceSettings;
use std::{process::Command, sync::Arc};

/// What a test reads of an entry: a heading's (id, words, note and tooltip, usable), an item's
/// (id, tooltip, choosable) with its tick.
#[derive(Debug, PartialEq)]
enum Seen {
    Heading(String, String, Option<(String, String)>, Availability),
    Item(String, Option<String>, Availability, Option<Check>),
}

const ON: Availability = Availability::Enabled;
const OFF: Availability = Availability::Disabled;

fn models(values: &[(&str, &str)]) -> ConfigOption {
    let choices = values.iter().map(|(value, name)| ConfigChoice {
        value: (*value).into(),
        name: (*name).into(),
        description: Some(format!("About {name}")),
    });
    ConfigOption {
        id: "model".into(),
        name: "Model".into(),
        category: Some("model".into()),
        current: values[0].0.into(),
        choices: choices.collect(),
        legacy_model: false,
    }
}

/// Every engine but Gemini is installed.
fn installed(provider: Provider) -> ProviderStatus {
    ProviderStatus {
        available: provider != Provider::Gemini,
        executable: None,
        error: None,
        package: None,
    }
}

/// A ready Claude session offering Opus and Sonnet; Codex signed in with its models read before;
/// Gemini not installed.
fn picker(view: &Entity<Workspace>, cx: &mut VisualTestContext) {
    let program = std::env::current_exe().expect("this test's program");
    let mut command = Command::new(program);
    command.arg("--list");
    let session = AgentSession::spawn_command(Provider::Claude, command, &std::env::temp_dir());
    view.update(cx, |workspace, cx| {
        workspace.agent_list.update(cx, |list, cx| {
            list.providers = Provider::ALL
                .map(|provider| (provider, installed(provider)))
                .into();
            list.accounts = Some(Provider::ALL.map(signed_in).into());
            let mut cache = ModelCache::default();
            cache.record(
                Provider::Codex,
                &models(&[("gpt", "GPT"), ("mini", "GPT Mini")]),
            );
            list.use_model_cache(std::env::temp_dir().join("unused.json"), cache);
            list.set_folder(Some(crate::shell_data::ShellFolder {
                root: "project".into(),
                generation: 1,
            }));
            let started = AgentStarted {
                place: crate::shell_data::Workplace::Project(crate::shell_data::ShellFolder {
                    root: "project".into(),
                    generation: 1,
                }),
                provider: Provider::Claude,
                result: session,
            };
            list.agent_ready(started, cx);
            let view = list.agents[0].view.clone();
            view.update(cx, |view, _| {
                view.snapshot.status = AgentStatus::Ready;
                let opus = models(&[("opus", "Opus"), ("sonnet", "Sonnet")]);
                view.snapshot.config_options = vec![opus];
            });
        })
    });
}

fn signed_in(provider: Provider) -> Account {
    Account {
        provider,
        cli: None,
        sign_in: SignIn::SignedIn(None),
    }
}

fn seen(entry: &Entry) -> Seen {
    match entry {
        Entry::Heading(group) => {
            let note = group.note.as_ref().map(ToString::to_string);
            let tooltip = group.tooltip.as_ref().map(ToString::to_string);
            let why = note.zip(tooltip);
            let (id, text) = (group.id.clone(), group.text.to_string());
            Seen::Heading(id, text, why, group.availability)
        }
        Entry::Item(item) => {
            let (id, _, tooltip, enabled) = item.seen();
            let availability = Availability::from(enabled);
            Seen::Item(
                id.into(),
                tooltip.map(Into::into),
                availability,
                item.check(),
            )
        }
        _ => panic!("the model menu holds headings and models only"),
    }
}

fn menu(view: &Entity<Workspace>, cx: &mut VisualTestContext) -> Vec<Seen> {
    view.read_with(cx, |workspace, cx| {
        let entries = workspace.model_entries(0, Availability::Enabled, cx);
        entries.iter().map(seen).collect()
    })
}

/// An engine's heading; greyed, with `why` (its note, then its tooltip) when it can't be used.
fn heading(engine: &str, words: &str, why: Option<(&str, &str)>) -> Seen {
    let id = format!("agent-model-group-{engine}");
    let usable = Availability::from(why.is_none());
    let why = why.map(|(note, tooltip)| (note.to_owned(), tooltip.to_owned()));
    Seen::Heading(id, words.into(), why, usable)
}

fn model(id: &str, tooltip: &str, enabled: Availability, check: Check) -> Seen {
    Seen::Item(id.into(), Some(tooltip.into()), enabled, Some(check))
}

#[gpui::test]
fn unit_each_engine_heads_its_models_in_order_the_current_one_ticked(cx: &mut TestAppContext) {
    let (view, cx, _store) = open(WorkspaceSettings::default(), cx);
    picker(&view, cx);
    let gemini = "Gemini CLI isn't installed. Install Node.js so Orin can fetch Gemini CLI, then sign in with Gemini CLI.";
    assert_eq!(
        menu(&view, cx),
        vec![
            heading("claude", "Claude", None),
            model("agent-option-model-opus", "About Opus", ON, Check::Current),
            model(
                "agent-option-model-sonnet",
                "About Sonnet",
                ON,
                Check::Other
            ),
            heading("codex", "ChatGPT", None),
            model("agent-model-codex-gpt", "About GPT", ON, Check::Other),
            model("agent-model-codex-mini", "About GPT Mini", ON, Check::Other),
            heading("gemini", "Gemini", Some(("Not installed", gemini))),
        ]
    );
}

#[gpui::test]
fn unit_each_model_shows_its_description(cx: &mut TestAppContext) {
    let (view, cx, _store) = open(WorkspaceSettings::default(), cx);
    picker(&view, cx);
    let details: Vec<Option<String>> = view.read_with(cx, |workspace, cx| {
        let entries = workspace.model_entries(0, Availability::Enabled, cx);
        let items = entries.iter().filter_map(|entry| match entry {
            Entry::Item(item) => Some(item.detail_text().map(Into::into)),
            _ => None,
        });
        items.collect()
    });
    assert_eq!(details[0].as_deref(), Some("About Opus"));
    assert_eq!(details[2].as_deref(), Some("About GPT"));
}

/// The first session has been sent a message, and is then in `status`.
fn spoken(view: &Entity<Workspace>, status: AgentStatus, cx: &mut VisualTestContext) {
    view.update(cx, |workspace, cx| {
        let session = workspace.agent_list.read(cx).agents[0].view.clone();
        session.update(cx, |session, _| {
            let said = AgentMessage::new(MessageRole::User, "Fix the build");
            session.snapshot.messages.push(Arc::new(said));
            session.snapshot.status = status;
        });
    });
}

#[gpui::test]
fn unit_after_the_first_message_another_engines_models_can_still_be_chosen(
    cx: &mut TestAppContext,
) {
    let (view, cx, _store) = open(WorkspaceSettings::default(), cx);
    picker(&view, cx);
    spoken(&view, AgentStatus::Ready, cx);
    let menu = menu(&view, cx);
    let opus = model("agent-option-model-opus", "About Opus", ON, Check::Current);
    assert_eq!(menu[1], opus, "its own engine still changes model");
    let gpt = model("agent-model-codex-gpt", "About GPT", ON, Check::Other);
    assert_eq!(menu[4], gpt, "choosing it carries the conversation over");
}

#[gpui::test]
fn unit_while_a_turn_runs_or_asks_another_engines_models_wait(cx: &mut TestAppContext) {
    for status in [AgentStatus::Working, AgentStatus::WaitingPermission] {
        let (view, cx, _store) = open(WorkspaceSettings::default(), cx);
        picker(&view, cx);
        spoken(&view, status, cx);
        let gpt = model("agent-model-codex-gpt", wait_for_agent(), OFF, Check::Other);
        assert_eq!(menu(&view, cx)[4], gpt, "{status:?}");
    }
}

#[gpui::test]
fn unit_a_signed_out_engine_says_so_under_its_greyed_heading(cx: &mut TestAppContext) {
    let (view, cx, _store) = open(WorkspaceSettings::default(), cx);
    picker(&view, cx);
    view.update(cx, |workspace, cx| {
        workspace.agent_list.update(cx, |list, _| {
            if let Some(accounts) = list.accounts.as_mut() {
                accounts[1].sign_in = SignIn::SignedOut;
            }
        })
    });
    let why = ("Not signed in", "Sign in to Codex in Settings › Accounts");
    assert_eq!(menu(&view, cx)[3], heading("codex", "ChatGPT", Some(why)));
}
