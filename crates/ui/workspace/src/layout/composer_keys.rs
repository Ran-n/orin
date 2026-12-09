/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 16:35:21.243825
+ Revised: 	2026/12/02 16:35:21.243825
*/

//! Moving the keyboard to the agent and back: **Go to the message box and back** (Ctrl+Shift+I,
//! Cmd+Escape on macOS) shows the selected agent's conversation with the keyboard in its message
//! box, and from there gives the keyboard back to where it came from (the document, the
//! terminal, a Files row), else to the open document. **Go to the last message** rings the
//! conversation's last row. Without an agent session both do nothing.

use super::super::{FocusComposer, FocusLastMessage, ToggleFocusView};
use crate::{shared::SharedAccess, workspace::Workspace};
use gpui::{Context, Div, FocusHandle, Window, prelude::*};

impl Workspace {
    pub(super) fn composer_keys(root: Div, cx: &mut Context<Self>) -> Div {
        root.on_action(
            cx.listener(|view, _: &FocusComposer, window, cx| view.toggle_composer(window, cx)),
        )
        .on_action(
            cx.listener(|view, _: &FocusLastMessage, window, cx| {
                view.focus_last_message(window, cx)
            }),
        )
        .on_action(cx.listener(|view, _: &ToggleFocusView, _, cx| view.toggle_focus_view(cx)))
    }

    /// Switch every conversation between the full view and the focus view.
    pub(crate) fn toggle_focus_view(&mut self, cx: &mut Context<Self>) {
        let view = self.edit_settings(cx, |settings| {
            let chat = &mut settings.agent_chat;
            chat.conversation_view = chat.conversation_view.toggled();
            chat.conversation_view
        });
        tracing::info!(target: "orin::agents", ?view, "conversation view toggled");
        self.agent_list.update(cx, |list, cx| list.poll(cx));
        cx.notify();
    }

    /// The selected session's message box handle, when there is a session.
    fn selected_composer(&self, cx: &Context<Self>) -> Option<FocusHandle> {
        let list = self.agent_list.read(cx);
        let index = list.selected_session(cx)?;
        Some(
            list.agents[index]
                .view
                .read(cx)
                .composer
                .read(cx)
                .focus
                .clone(),
        )
    }

    /// The open document's editor, which takes the keyboard when nothing else is to go back to.
    fn document_focus(&self, cx: &Context<Self>) -> Option<FocusHandle> {
        let code = self.code_view.read(cx);
        Some(code.editor.as_ref()?.read(cx).focus.clone())
    }

    /// Into the message box from anywhere else; out of it back to where the keyboard was.
    pub(crate) fn toggle_composer(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(composer) = self.selected_composer(cx) else {
            return;
        };
        if composer.is_focused(window) {
            let back = self.return_focus.take().or_else(|| self.document_focus(cx));
            if let Some(back) = back {
                window.focus(&back);
            }
            return;
        }
        self.return_focus = window.focused(cx);
        self.show_selected_agent(window, cx);
    }

    /// Show the selected conversation with the keyboard on its last row.
    pub(crate) fn focus_last_message(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let list = self.agent_list.read(cx);
        let Some(index) = list.selected_session(cx) else {
            return;
        };
        let view = list.agents[index].view.clone();
        self.leave_page(window, cx);
        self.reveal_conversation(window, cx);
        view.update(cx, |view, cx| view.focus_last_row(window, cx));
    }
}
