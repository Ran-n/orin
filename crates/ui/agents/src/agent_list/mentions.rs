/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/30 05:41:51.002255
+ Revised: 	2026/12/02 16:35:27.816697
*/

//! What the conversations need from the list for what they send besides their text: Settings ›
//! Agents' choices, word that the project's files changed, and the document open in the editor.

use super::AgentList;
use crate::{
    agent_view::{
        AgentView,
        context::{ChoicesSetting, SendChoices},
        mention_menu::IgnoredSetting,
    },
    shared::SharedAccess,
    shell_data::OpenDocument,
};
use gpui::Context;
use orin_project::Ignored;
use std::rc::Rc;

impl AgentList {
    /// Settings › Agents' choice of whether `@` lists the files Git ignores, read when the list is.
    pub(super) fn ignored_setting(&self) -> IgnoredSetting {
        let shared = self.shared().clone();
        Rc::new(move |cx| {
            if shared
                .read(cx)
                .settings
                .agent_chat
                .mentions_leave_out_ignored
            {
                Ignored::LeftOut
            } else {
                Ignored::Included
            }
        })
    }

    /// The project's files changed on disk or were refreshed: each conversation's `@` list is
    /// read again when next needed.
    pub fn project_files_changed(&mut self, cx: &mut Context<Self>) {
        for tab in self.project_sessions() {
            tab.view.update(cx, AgentView::project_files_changed);
        }
    }

    /// Settings › Agents' choices of what goes with a message, read when one is written.
    pub(super) fn choices_setting(&self) -> ChoicesSetting {
        let shared = self.shared().clone();
        Rc::new(move |cx| {
            let chat = &shared.read(cx).settings.agent_chat;
            SendChoices {
                open_file: chat.send_open_file,
                selection: chat.send_selection,
            }
        })
    }

    /// The document open in the editor group last used, and its selected lines: each of the
    /// project's conversations' chip follows it. A chat has no project, so no file of it goes.
    pub fn set_open_document(&mut self, document: Option<OpenDocument>, cx: &mut Context<Self>) {
        if self.open_document == document {
            return;
        }
        self.open_document = document;
        for tab in self.project_sessions() {
            let document = self.open_document.clone();
            tab.view
                .update(cx, |view, cx| view.set_open_document(document, cx));
        }
    }

    /// The document a new conversation starts with.
    pub(super) fn open_document(&self) -> Option<OpenDocument> {
        self.open_document.clone()
    }

    /// Put `@mention ` at the caret of the selected session's message box and move the keyboard
    /// there; nothing without a session.
    pub fn mention_in_selected(
        &mut self,
        mention: &str,
        window: &mut gpui::Window,
        cx: &mut Context<Self>,
    ) {
        let Some(index) = self.selected_session(cx) else {
            return;
        };
        self.agents[index]
            .view
            .update(cx, |view, cx| view.insert_mention(mention, window, cx));
    }

    /// Settings › Agents as a whole, read when a key in the message box needs it.
    pub(super) fn chat_setting(&self) -> crate::agent_view::send_keys::ChatSetting {
        let shared = self.shared().clone();
        Rc::new(move |cx| shared.read(cx).settings.agent_chat.clone())
    }

    /// Settings › Agents' threshold for the context meter, read when the meter is drawn.
    pub(super) fn meter_setting(&self) -> crate::agent_layout::context_meter::MeterSetting {
        let shared = self.shared().clone();
        Rc::new(move |cx| shared.read(cx).settings.agent_chat.context_from)
    }
}
