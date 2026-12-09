/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/01 05:58:35.665756
+ Revised: 	2026/12/02 16:35:32.710704
*/

//! Which window a menu is open in, and the controls its button and rows are recorded in: the main
//! window's, or a chat window's own.

use crate::{
    controls::{ControlBounds, Controls},
    workspace::Workspace,
};
use gpui::{App, WindowId};

impl Workspace {
    /// The controls drawn in the window `host`: the main window's, or a chat window's own.
    pub(crate) fn controls_in(&self, host: WindowId, cx: &App) -> Controls {
        let list = self.agent_list.read(cx);
        let chat = self
            .chats
            .folder_of(host)
            .and_then(|folder| list.chat_view(folder));
        chat.map_or_else(
            || self.controls.clone(),
            |view| view.read(cx).controls.clone(),
        )
    }

    /// The controls the open menu's rows are recorded in.
    pub(crate) fn menu_controls(&self) -> Controls {
        let open = self.menu.open.as_ref();
        open.map_or_else(|| self.controls.clone(), |open| open.controls.clone())
    }
}

/// Where the control `anchor_id` is in `controls`; logs when it is not on screen.
pub(super) fn anchor_bounds(anchor_id: &str, controls: &Controls) -> Option<ControlBounds> {
    let anchor = controls.borrow().get(anchor_id).cloned();
    if anchor.is_none() {
        tracing::warn!(target: "orin::desktop", anchor_id, "menu button was not on screen");
    }
    anchor
}
