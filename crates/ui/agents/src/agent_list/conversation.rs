/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/17 13:47:18.521956
+ Revised: 	2026/12/02 16:35:27.517428
*/

//! The selected session's conversation across the region's width, with its model, effort and
//! mode inside the message box; before any session runs, the agent launchers.

mod empty;
mod options;

pub use options::attach_chips;

use super::AgentList;
use crate::{
    controls::Controls,
    shared::{Shared, SharedAccess},
    theme,
};
use gpui::{Context, Entity, ScrollHandle, Window, prelude::*};

pub struct ConversationPane {
    shared: Entity<Shared>,
    controls: Controls,
    list: Entity<AgentList>,
    /// How far the launchers are scrolled.
    launchers_scroll: ScrollHandle,
}

impl SharedAccess for ConversationPane {
    fn shared(&self) -> &Entity<Shared> {
        &self.shared
    }
}

impl ConversationPane {
    pub fn new(list: Entity<AgentList>, cx: &mut Context<Self>) -> Self {
        cx.observe(&list, |_, _, cx| cx.notify()).detach();
        let (shared, controls) = {
            let list = list.read(cx);
            (list.shared.clone(), list.controls.clone())
        };
        Self {
            shared,
            controls,
            list,
            launchers_scroll: ScrollHandle::new(),
        }
    }
}

impl Render for ConversationPane {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let Some(selected) = self.list.read(cx).selected_session(cx) else {
            return theme::column()
                .flex_1()
                .child(self.empty_agents(window.scale_factor(), cx))
                .into_any_element();
        };
        let view = self.list.read(cx).agents[selected].view.clone();
        attach_chips(&self.list, &view, cx);
        theme::column()
            .flex_1()
            .min_h_0()
            .w_full()
            .child(view)
            .into_any_element()
    }
}
