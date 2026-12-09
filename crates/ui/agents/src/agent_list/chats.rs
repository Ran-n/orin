/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/01 05:58:34.334613
+ Revised: 	2026/12/02 16:35:27.465013
*/

//! Plain chats: Orin sessions that belong to no project, each in a scratch folder of its own
//! (`orin_agents::chat_store`) and shown in a window of its own. They sit after the project's
//! sessions in the list, so a project session's index is the same whether chats are open or not;
//! the main window lists them under "Chats" and shows only the project's.
//!
//! Doesn't own: the chat's window (the workspace's `chat_window`) or ending a chat (`closing.rs`).

use super::{AgentList, AgentTab, NO_ENGINE, launch::NO_CHATS_FOLDER};
use crate::{agent_view::AgentView, shared::SharedAccess, shell_data::Workplace};
use gpui::{App, Context, Entity, EntityId};
use orin_agents::chat_store;
use std::path::{Path, PathBuf};

impl AgentList {
    /// Where chats keep their folders: `<data>/chats`, or the test's own folder; `None` when the
    /// system has no data folder.
    pub fn set_chats_root(&mut self, root: Option<PathBuf>) {
        self.chats = root;
    }

    pub(super) fn chats_root(&self) -> Option<&Path> {
        self.chats.as_deref()
    }

    /// The folder this Orin's chats work in, which a quit deletes whole.
    pub fn chats_of_this_run(&self) -> Option<PathBuf> {
        self.chats_root().map(chat_store::process_folder)
    }

    /// Start a chat with Orin, on the engine a new session starts on, in a new folder of its own;
    /// when it can't start, the banner says why. Its window opens once it has started.
    pub fn launch_chat(&mut self, cx: &mut Context<Self>) {
        if let Some(reason) = self.chat_block(cx) {
            let setup = if reason == NO_ENGINE {
                ". Open Settings › Accounts to set one up."
            } else {
                "."
            };
            return self.fail(format!("{reason}{setup}"), cx);
        }
        let (Some(engine), Some(root)) = (self.orin_engine(cx), self.chats.clone()) else {
            return self.fail(NO_CHATS_FOLDER, cx);
        };
        let folder = chat_store::new_chat_folder(&root);
        tracing::info!(target: "orin::agents", engine = engine.label(), "a chat starts");
        self.start(engine, Workplace::Chat(folder), cx);
    }

    /// How many sessions belong to the project: they come first in the list.
    pub fn project_count(&self) -> usize {
        self.agents
            .iter()
            .position(|tab| tab.place.is_chat())
            .unwrap_or(self.agents.len())
    }

    /// The project's sessions, which the main window shows.
    pub fn project_sessions(&self) -> &[AgentTab] {
        &self.agents[..self.project_count()]
    }

    /// Each chat's place in the list and its tab, in the order they started.
    pub fn chat_sessions(&self) -> impl Iterator<Item = (usize, &AgentTab)> {
        let first = self.project_count();
        self.agents.iter().enumerate().skip(first)
    }

    /// The place in the list of the chat working in `folder`.
    pub fn chat_index(&self, folder: &Path) -> Option<usize> {
        self.agents
            .iter()
            .position(|tab| tab.chat() == Some(folder))
    }

    /// The conversation of the chat working in `folder`, while it is open.
    pub fn chat_view(&self, folder: &Path) -> Option<&Entity<AgentView>> {
        self.chat_index(folder)
            .map(|index| &self.agents[index].view)
    }

    /// Whether the conversation shown as `view` is a chat's.
    pub(super) fn is_chat_view(&self, view: EntityId) -> bool {
        self.agents
            .iter()
            .any(|tab| tab.view.entity_id() == view && tab.place.is_chat())
    }

    /// Whether a chat's agent is in the middle of a turn or holds an unsent message, so closing
    /// its window would lose something.
    pub fn chat_in_use(&self, folder: &Path, cx: &App) -> bool {
        self.chat_view(folder).is_some_and(|view| {
            let view = view.read(cx);
            view.snapshot.is_busy() || view.has_draft(cx)
        })
    }

    /// End the chat working in `folder`, as closing its window does: its engine stops and its
    /// folder goes; an unsent message is dropped with it, which the window asked about first.
    pub fn end_chat(&mut self, folder: &Path, cx: &mut Context<Self>) {
        let Some(index) = self.chat_index(folder) else {
            return;
        };
        let view = self.agents[index].view.clone();
        view.update(cx, |view, cx| view.discard_draft(cx));
        self.close(index, cx);
    }

    /// Bring the window of the chat at `index` to the front.
    pub(super) fn show_chat(&self, index: usize, cx: &mut Context<Self>) {
        if let Some(folder) = self.agents.get(index).and_then(AgentTab::chat) {
            cx.emit(super::AgentListEvent::ShowChat(folder.to_owned()));
        }
    }

    /// Delete what earlier Orins that ended without quitting left of their chats, off the UI
    /// thread; what is found is logged.
    pub fn sweep_chat_leftovers(&self) {
        let Some(root) = self.chats.clone() else {
            return;
        };
        let spawned = std::thread::Builder::new()
            .name("orin-chat-sweep".into())
            .spawn(move || {
                match chat_store::sweep_leftovers(&root) {
                    Ok(0) => {}
                    Ok(removed) => {
                        tracing::info!(target: "orin::agents", removed, "Chats an earlier Orin left were deleted");
                    }
                    Err(error) => {
                        tracing::warn!(target: "orin::agents", %error, "Chats of an earlier Orin could not be looked for");
                    }
                }
            });
        if let Err(error) = spawned {
            tracing::warn!(target: "orin::agents", %error, "The sweep of earlier chats could not start");
        }
    }
}
