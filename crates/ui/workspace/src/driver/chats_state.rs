/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/01 05:58:33.805870
+ Revised: 	2026/12/09 21:41:23.829722
*/

//! The chat windows as the test driver reads them: each chat's folder, its window's title and
//! width, its place in the agent list, and the controls drawn in it, where they are in that window.

use crate::workspace::Workspace;
use gpui::App;
use serde_json::{Value, json};

impl Workspace {
    pub(super) fn chats_state(&self, cx: &App) -> Value {
        let list = self.agent_list.read(cx);
        let windows = self.chats.iter().filter_map(|(folder, window)| {
            let chat = window
                .read(cx)
                .inspect_err(|error| {
                    tracing::warn!(target: "orin::driver", %error, "a chat window left out of the state: it can't be read");
                })
                .ok()?;
            let view = list.chat_view(folder);
            let controls = view.map(|view| {
                let controls = view.read(cx).controls.borrow();
                json!(controls.values().collect::<Vec<_>>())
            });
            Some(json!({
                "folder": super::state::slashed(folder),
                "title": chat.title,
                "window_width": chat.width,
                "session": list.chat_index(folder),
                "controls": controls.unwrap_or_else(|| json!([])),
            }))
        });
        json!({"chat_windows": windows.collect::<Vec<_>>()})
    }
}
