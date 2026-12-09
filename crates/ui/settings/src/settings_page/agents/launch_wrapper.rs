/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 16:35:21.132450
+ Revised: 	2026/12/02 16:35:21.132450
*/

//! Settings › Agents › Launch's wrapper check: when a wrapper field loses the keyboard, the
//! program it names is looked for, as a path or on the agents' search path, and the field is
//! outlined with "No such program" when it isn't there.

use super::launch_fields::{AGENTS, text_of};
use crate::{settings_page::SettingsPage, shared::SharedAccess};
use gpui::{Context, Window};
use orin_process::launch::{Discovery, resolve, tool_path};
use orin_settings::WorkspaceSettings;
use std::path::Path;

/// Whether `wrapper` can be run: a path as given, or a name on the agents' search path.
fn wrapper_found(wrapper: &Path, settings: &WorkspaceSettings) -> bool {
    let path = tool_path(&settings.tool_directories, Discovery::Installations);
    resolve(wrapper, path.as_deref()).is_some()
}

impl SettingsPage {
    /// Listen for each wrapper field losing the keyboard, once a window draws the page.
    pub(crate) fn listen_for_wrappers(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        for index in 0..self.launch.agents.len() {
            if self.launch.agents[index].blur.is_some() {
                continue;
            }
            let focus = self.launch.agents[index].wrapper.read(cx).focus.clone();
            let blur = cx.on_blur(&focus, window, move |page, _, cx| {
                page.check_wrapper(index, cx)
            });
            self.launch.agents[index].blur = Some(blur);
        }
    }

    /// Look for agent `index`'s wrapper, and outline its field when it isn't there.
    pub(crate) fn check_wrapper(&mut self, index: usize, cx: &mut Context<Self>) {
        let text = text_of(&self.launch.agents[index].wrapper, cx);
        let wrapper = text.trim();
        let missing = !wrapper.is_empty() && !wrapper_found(Path::new(wrapper), self.settings(cx));
        if missing {
            tracing::info!(target: "orin::settings", agent = AGENTS[index].0, "launch wrapper not found");
        }
        self.launch.agents[index].wrapper_missing = missing;
        cx.notify();
    }
}
