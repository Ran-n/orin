// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/11 17:28:14.881191
//+ Revised: 	2026/11/18 00:34:05.937617
// -----------------------------------------------------------------------------

//! Polling the running sessions.

use crate::{agent_list::AgentList, terminal_panel::TerminalPanel, workspace::Workspace};
use gpui::Context;

impl Workspace {
    pub fn poll_sessions(&mut self, cx: &mut Context<Self>) {
        self.agent_list.update(cx, AgentList::poll);
        self.terminal.update(cx, TerminalPanel::poll);
    }
}
