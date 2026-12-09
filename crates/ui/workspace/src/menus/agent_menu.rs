/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/17 13:47:18.859737
+ Revised: 	2026/12/02 16:35:32.432810
*/

//! The menu of + New agent: Orin, the one agent, a chat with Orin in its own window, then the
//! way to set up the engines it runs on.

use super::entry::{Entry, Item};
use crate::{agent_list::ORIN, shared::SharedAccess, workspace::Workspace};
use gpui::App;
use orin_settings::SettingsSection;

pub(crate) const NEW_ORIN_ID: &str = "new-agent-orin";
pub(crate) const NEW_CHAT_ID: &str = "new-agent-chat";
/// The entry that starts a chat, in + New agent and the account menu.
pub(crate) const NEW_CHAT: &str = "New chat";

impl Workspace {
    pub(super) fn new_agent_entries(&self, cx: &App) -> Vec<Entry> {
        vec![
            Entry::Item(self.orin_item(cx)),
            Entry::Item(self.new_chat_item(NEW_CHAT_ID, cx)),
            Entry::Separator,
            Entry::Item(self.setup_item(cx)),
        ]
    }

    /// Starts Orin on the engine of the last model chosen; greyed with the reason when it can't.
    fn orin_item(&self, cx: &App) -> Item {
        let block = self.agent_list.read(cx).orin_block(cx);
        Item::new(NEW_ORIN_ID, ORIN, |view, _, cx| {
            view.agent_list.update(cx, |list, cx| list.launch_orin(cx))
        })
        .enabled(block.is_none())
        .tooltip(block)
    }

    /// Starts a chat with Orin in a window of its own, with or without a project; greyed with the
    /// reason when it can't.
    pub(super) fn new_chat_item(&self, id: &'static str, cx: &App) -> Item {
        let block = self.agent_list.read(cx).chat_block(cx);
        Item::new(id, NEW_CHAT, |view, _, cx| view.new_chat(cx))
            .enabled(block.is_none())
            .tooltip(block)
    }

    /// Opens the Accounts settings, where agents are set up.
    fn setup_item(&self, cx: &App) -> Item {
        Item::new("new-agent-setup", "Set up agents…", |view, window, cx| {
            view.open_settings(SettingsSection::Accounts, window, cx)
        })
        .enabled(!self.closing(cx))
    }
}

#[cfg(test)]
mod tests;
