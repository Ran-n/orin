/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/01 05:58:35.432739
+ Revised: 	2026/12/02 16:35:31.316515
*/

//! A plain chat's own window: Orin's title bar, then the conversation and its message box filling
//! the rest, in the window's own size and place (720 × 800 the first time, then where the last one
//! was left). It draws the chat the agent list keeps for its folder; the main window's workspace
//! keeps the rest (the menus, the settings, quitting), so this window asks it for them.
//!
//! Doesn't own: starting or ending the chat (`AgentList`), or what the workspace does when a chat
//! starts or ends (`workspace/chats.rs`).

mod closing;
mod opening;
#[cfg(test)]
mod tests;
mod title;
mod windows;

pub use opening::{ChatParts, open_chat_window};
pub use windows::ChatWindows;

use crate::{DefaultTextSize, LargerText, SmallerText};
use crate::{
    NewChat, Quit,
    agent_list::{AgentList, attach_chips},
    agent_view::AgentView,
    controls::Controls,
    shared::{Shared, SharedAccess},
    theme,
    workspace::Workspace,
};
use gpui::{AnyElement, Context, Div, Entity, WeakEntity, Window, div, prelude::*, rgb};
use std::path::PathBuf;

const KEY_CONTEXT: &str = "ChatWindow";

pub struct ChatWindow {
    shared: Entity<Shared>,
    workspace: WeakEntity<Workspace>,
    list: Entity<AgentList>,
    /// The folder of the chat it shows, by which the list finds it.
    folder: PathBuf,
    /// Whether closing waits for the user to say the chat may end.
    asking: closing::Asking,
    /// The title last set, so it changes only when it has to.
    pub title: String,
    /// How wide it was when last drawn, in logical pixels.
    pub width: f32,
}

impl SharedAccess for ChatWindow {
    fn shared(&self) -> &Entity<Shared> {
        &self.shared
    }
}

impl Render for ChatWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        theme::apply(&self.settings(cx).appearance);
        // GPUI spacing helpers are in rems, so the window follows the chosen text size.
        window.set_rem_size(theme::scaled(theme::REM));
        self.width = f32::from(window.viewport_size().width);
        let view = self.view(cx);
        if let Some(view) = &view {
            // Read before the controls of the last frame are forgotten.
            self.follow_menu(window, cx);
            view.read(cx).controls.borrow_mut().clear();
            attach_chips(&self.list, view, cx);
            self.sync_title(view, window, cx);
        }
        let root = theme::column()
            .relative()
            .size_full()
            .bg(rgb(theme::colors().background))
            .text_color(rgb(theme::colors().text))
            .font_family(theme::interface_font())
            .text_size(theme::scaled(theme::TEXT_SIZE))
            .key_context(KEY_CONTEXT);
        // While Orin quits no key acts, as in the main window.
        let root = if self.closing(cx) {
            root
        } else {
            self.with_actions(root, cx)
        };
        root.child(self.title_bar(window, cx))
            .children(self.close_question(cx))
            .child(div().flex().flex_1().min_h_0().w_full().children(view))
            .children(self.menu_overlay(window, cx))
    }
}

impl ChatWindow {
    /// The chat's conversation, while the list has it.
    fn view(&self, cx: &Context<Self>) -> Option<Entity<AgentView>> {
        self.list.read(cx).chat_view(&self.folder).cloned()
    }

    /// The controls of this window: its conversation's, which its own buttons join.
    fn controls(&self, cx: &Context<Self>) -> Controls {
        self.view(cx)
            .map(|view| view.read(cx).controls.clone())
            .unwrap_or_default()
    }

    /// The shortcuts that work in a chat window: a new chat, quit, and the text size.
    fn with_actions(&self, root: Div, cx: &mut Context<Self>) -> Div {
        root.on_action(cx.listener(|chat, _: &NewChat, _, cx| chat.new_chat(cx)))
            .on_action(cx.listener(|chat, _: &Quit, window, cx| chat.quit(window, cx)))
            .on_action(cx.listener(|chat, _: &LargerText, _, cx| chat.step_text_size(1., cx)))
            .on_action(cx.listener(|chat, _: &SmallerText, _, cx| chat.step_text_size(-1., cx)))
            .on_action(cx.listener(|chat, _: &DefaultTextSize, _, cx| chat.default_text_size(cx)))
    }

    fn new_chat(&self, cx: &mut Context<Self>) {
        self.list.update(cx, AgentList::launch_chat);
    }

    fn quit(&self, window: &mut Window, cx: &mut Context<Self>) {
        let asked = self.workspace.update(cx, |workspace, cx| {
            workspace.begin_shutdown("quit from a chat window", window, cx)
        });
        if let Err(error) = asked {
            tracing::warn!(target: "orin::exit", %error, "The workspace was gone when a chat window asked to quit");
        }
    }

    /// The menu open in this window, such as the model chip's, drawn by the workspace that keeps it.
    fn menu_overlay(&self, window: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let drawn = self
            .workspace
            .update(cx, |workspace, cx| workspace.menu_overlay(window, cx));
        drawn.unwrap_or_else(|error| {
            tracing::debug!(target: "orin::desktop", %error, "no workspace to draw a chat window's menu");
            None
        })
    }

    /// Keep a menu open in this window under its chip, where the last frame put it.
    fn follow_menu(&self, window: &Window, cx: &mut Context<Self>) {
        let followed = self.workspace.update(cx, |workspace, cx| {
            if workspace
                .menu
                .open
                .as_ref()
                .is_some_and(|open| open.is_in(window))
            {
                workspace.follow_menu_anchor(cx);
            }
        });
        if let Err(error) = followed {
            tracing::debug!(target: "orin::desktop", %error, "no workspace to place a chat window's menu");
        }
    }
}
