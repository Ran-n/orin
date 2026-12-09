/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/01 05:58:36.605741
+ Revised: 	2026/12/02 16:35:33.733518
*/

//! What the main window does for the chats: start one (New chat, Ctrl+Shift+N), give each one a
//! window of its own once it has started, bring that window to the front from the agent list, close
//! it once the chat has ended, and open a menu pressed in it there.
//!
//! Doesn't own: the chat window itself (`chat_window`) or the chats' sessions (`AgentList`).

use super::Workspace;
use crate::{
    agent_list::AgentList,
    chat_window::{ChatParts, open_chat_window},
    menus::{Menu, MenuPress},
    shared::SharedAccess,
    test_window::Runner,
};
use gpui::{App, Context, Window, WindowId};
use orin_agents::chat_store;
use std::path::{Path, PathBuf};

const NO_CHAT_WINDOW: &str = "The chat's window could not open, so the chat was ended.";
/// With `--test-driver`: the folder the chats work in, never the user's data folder.
const TEST_CHATS_ENV: &str = "ORIN_TEST_CHATS";

/// A menu pressed in some window: the menu, the control it hangs from, and the window.
pub(crate) struct WindowPress<'a> {
    pub menu: &'a Menu,
    pub anchor: &'a str,
    pub window: WindowId,
}

impl Workspace {
    /// Tell the agent list where chats keep their folders, and clear what earlier Orins that
    /// ended without quitting left there.
    pub(super) fn prepare_chats(&self, cx: &mut App) {
        let root = self.chats_root();
        if root.is_none() {
            tracing::warn!(target: "orin::desktop", "no data folder, so no chat can start");
        }
        let history = root.as_deref().map(crate::agent_list::history::root_beside);
        self.agent_list.update(cx, |list, _| {
            list.set_history_root(history);
            list.set_chats_root(root);
            list.sweep_chat_leftovers();
        });
    }

    /// `<data>/chats`; the test's own folder under the UI test driver.
    fn chats_root(&self) -> Option<PathBuf> {
        let test = self
            .test_driver
            .then(|| std::env::var_os(TEST_CHATS_ENV))
            .flatten();
        test.map(PathBuf::from).or_else(chat_store::system_root)
    }

    /// `--chat`: a chat starts once the window has drawn, as New chat would start it.
    pub(super) fn chat_at_start(&self, window: &mut Window) {
        let list = self.agent_list.clone();
        window.on_next_frame(move |_, cx| list.update(cx, AgentList::launch_chat));
    }

    /// Start a chat with Orin in a window of its own; the banner says why when it can't.
    pub(crate) fn new_chat(&mut self, cx: &mut Context<Self>) {
        self.agent_list.update(cx, AgentList::launch_chat);
    }

    /// The chat in `folder` started: open its window, once nothing else is being changed.
    pub(crate) fn chat_started(&mut self, folder: PathBuf, cx: &mut Context<Self>) {
        let parts = ChatParts {
            shared: self.shared.clone(),
            workspace: cx.weak_entity(),
            list: self.agent_list.clone(),
            folder,
            runner: Runner::from(self.test_driver),
        };
        let workspace = cx.weak_entity();
        cx.defer(move |cx| {
            let folder = parts.folder.clone();
            let opened = open_chat_window(parts, cx);
            let kept = workspace.update(cx, |workspace, cx| workspace.keep_chat_window(folder, opened, cx));
            if let Err(error) = kept {
                tracing::debug!(target: "orin::desktop", %error, "a chat window opened as Orin closed");
            }
        });
    }

    /// Keep the chat's new window; one that couldn't open ends its chat, which would run unseen.
    fn keep_chat_window(
        &mut self,
        folder: PathBuf,
        opened: gpui::Result<gpui::WindowHandle<crate::chat_window::ChatWindow>>,
        cx: &mut Context<Self>,
    ) {
        match opened {
            Ok(window) => {
                tracing::info!(target: "orin::desktop", "a chat window opened");
                self.chats.insert(folder, window);
                cx.notify();
            }
            Err(error) => {
                tracing::error!(target: "orin::desktop", %error, "a chat window could not open");
                self.agent_list
                    .update(cx, |list, cx| list.end_chat(&folder, cx));
                self.fail(NO_CHAT_WINDOW, cx);
            }
        }
    }

    /// The chat in `folder` ended: its window closes.
    pub(crate) fn chat_ended(&mut self, folder: &Path, cx: &mut Context<Self>) {
        let Some(window) = self.chats.remove(folder) else {
            return;
        };
        cx.defer(move |cx| {
            if let Err(error) = window.update(cx, |_, window, _| window.remove_window()) {
                tracing::debug!(target: "orin::desktop", %error, "a chat window was already closed");
            }
        });
        cx.notify();
    }

    /// Bring the window of the chat in `folder` to the front.
    pub(crate) fn show_chat(&self, folder: &Path, cx: &mut App) {
        let Some(window) = self.chats.window_of(folder) else {
            return tracing::warn!(target: "orin::desktop", "a chat's window was asked for, but none is open");
        };
        if let Err(error) = window.update(cx, |_, window, _| window.activate_window()) {
            tracing::warn!(target: "orin::desktop", %error, "a chat window could not come to the front");
        }
    }

    /// Open or close a menu pressed in `press.window`: here, or in that chat window, once this
    /// update is over.
    pub(crate) fn toggle_menu_in(
        &mut self,
        press: WindowPress,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let open = MenuPress::new(press.menu.clone(), press.anchor);
        if window.window_handle().window_id() == press.window {
            return self.toggle_menu(open, window, cx);
        }
        let Some(chat) = self
            .chats
            .folder_of(press.window)
            .and_then(|folder| self.chats.window_of(folder))
        else {
            return tracing::warn!(target: "orin::desktop", "a menu was pressed in a window that has gone");
        };
        let (menu, anchor, workspace) = (press.menu.clone(), press.anchor.to_owned(), cx.entity());
        cx.defer(move |cx| {
            let toggled = chat.update(cx, |_, window, cx| {
                workspace.update(cx, |workspace, cx| {
                    workspace.toggle_menu(MenuPress::new(menu, &anchor), window, cx)
                })
            });
            if let Err(error) = toggled {
                tracing::warn!(target: "orin::desktop", %error, "a chat window's menu could not open");
            }
        });
    }
}
