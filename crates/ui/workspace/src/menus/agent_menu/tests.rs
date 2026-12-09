/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/01 01:20:05.488708
+ Revised: 	2026/12/02 16:35:32.459716
*/

//! The menu of + New agent: one Orin entry, New chat, and the way to set up agents, each greyed
//! with the reason when it can't start.

use super::super::entry::Entry;
use crate::{
    shell_data::ShellFolder,
    workspace::{Workspace, render_tests::open},
};
use gpui::{Entity, TestAppContext, VisualTestContext};
use orin_agents::{Provider, ProviderStatus};
use orin_settings::WorkspaceSettings;
use std::path::PathBuf;

/// The entries as a test reads them: (id, words, hover text, can be chosen), `None` for a line.
type Seen = Option<(String, String, Option<String>, bool)>;

fn entries(view: &Entity<Workspace>, cx: &mut VisualTestContext) -> Vec<Seen> {
    view.read_with(cx, |workspace, cx| {
        let entries = workspace.new_agent_entries(cx);
        entries.iter().map(seen).collect()
    })
}

fn seen(entry: &Entry) -> Seen {
    let Entry::Item(item) = entry else {
        return None;
    };
    let (id, label, tooltip, enabled) = item.seen();
    Some((id.into(), label.into(), tooltip.map(Into::into), enabled))
}

/// Claude installed, a folder for chats, and a project open.
fn ready(view: &Entity<Workspace>, cx: &mut VisualTestContext) {
    view.update(cx, |workspace, cx| {
        workspace.agent_list.update(cx, |list, _| {
            let status = ProviderStatus {
                available: true,
                executable: None,
                error: None,
                package: None,
            };
            list.providers = vec![(Provider::Claude, status)];
            list.set_chats_root(Some(PathBuf::from("chats")));
            list.set_folder(Some(ShellFolder {
                root: PathBuf::from("project"),
                generation: 1,
            }));
        })
    });
}

/// Orin's entry: its words, why it is greyed, whether it can be chosen.
fn orin(view: &Entity<Workspace>, cx: &mut VisualTestContext) -> (String, Option<String>, bool) {
    let (id, label, tooltip, enabled) = entries(view, cx)[0].clone().expect("an entry");
    assert_eq!(id, super::NEW_ORIN_ID);
    (label, tooltip, enabled)
}

#[gpui::test]
fn unit_the_menu_offers_orin_and_a_chat_then_the_way_to_set_up_agents(cx: &mut TestAppContext) {
    let (view, cx, _store) = open(WorkspaceSettings::default(), cx);
    ready(&view, cx);
    let entries = entries(&view, cx);
    assert_eq!(entries.len(), 4, "{entries:?}");
    assert_eq!(orin(&view, cx), ("Orin".into(), None, true));
    let chat = entries[1].clone().expect("an entry");
    assert_eq!(
        (chat.0.as_str(), chat.1.as_str(), chat.3),
        (super::NEW_CHAT_ID, super::NEW_CHAT, true)
    );
    assert_eq!(entries[2], None, "a separator");
    let setup = entries[3].clone().expect("an entry");
    assert_eq!(
        (setup.0.as_str(), setup.1.as_str()),
        ("new-agent-setup", "Set up agents…")
    );
}

#[gpui::test]
fn unit_orin_is_greyed_with_the_reason_it_cannot_start(cx: &mut TestAppContext) {
    let (view, cx, _store) = open(WorkspaceSettings::default(), cx);
    let none = orin(&view, cx);
    assert_eq!(
        none,
        ("Orin".into(), Some("No agent is set up".into()), false)
    );
    ready(&view, cx);
    view.update(cx, |workspace, cx| {
        workspace
            .agent_list
            .update(cx, |list, _| list.set_folder(None))
    });
    let reason = orin(&view, cx).1;
    assert_eq!(reason.as_deref(), Some("Open a project first"));
    ready(&view, cx);
    view.update(cx, |workspace, cx| {
        workspace.shared.as_mut(cx).closing = true
    });
    assert_eq!(orin(&view, cx).1.as_deref(), Some("Orin is closing"));
}

#[gpui::test]
fn unit_new_chat_needs_no_project_and_is_greyed_with_the_reason_it_cannot_start(
    cx: &mut TestAppContext,
) {
    let (view, cx, _store) = open(WorkspaceSettings::default(), cx);
    let chat = |cx: &mut VisualTestContext| entries(&view, cx)[1].clone().expect("an entry");
    let none = chat(cx);
    assert_eq!(
        (none.2.as_deref(), none.3),
        (Some("No agent is set up"), false)
    );
    ready(&view, cx);
    view.update(cx, |workspace, cx| {
        workspace
            .agent_list
            .update(cx, |list, _| list.set_folder(None))
    });
    let free = chat(cx);
    assert_eq!((free.2, free.3), (None, true), "no project needed");
    view.update(cx, |workspace, cx| {
        workspace.shared.as_mut(cx).closing = true
    });
    assert_eq!(chat(cx).2.as_deref(), Some("Orin is closing"));
}
