// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/15 21:40:55.956283
//+ Revised: 	2026/11/27 02:22:08.883319
// -----------------------------------------------------------------------------

//! Settings › Accounts: the extra folders Orin searches for the agents' command-line tools; the
//! terminal is told the new search path through the window.

use super::{AccountsEvent, AccountsSection};
use crate::{
    assets::Icon,
    controls::{ControlSpec, icon},
    folders::{Picked, pick_folder},
    shared::SharedAccess,
    theme,
};
use gpui::{AnyElement, Context, Div, prelude::*, rgb};
use orin_process::launch;
use orin_settings::MAX_TOOL_DIRECTORIES;
use std::path::{Path, PathBuf};

const UNUSABLE_NAME: &str =
    "This folder's name can't be used in a search path. Choose another folder.";

/// What the window says when a tool folder can't be added because the list is full.
fn tool_folders_full() -> String {
    format!(
        "Orin keeps up to {MAX_TOOL_DIRECTORIES} tool folders. Remove one before adding another."
    )
}

/// Why `path` can't join `directories`, if it can't: one folder whose name holds the separator
/// would make the whole search path impossible.
fn refusal(directories: &[PathBuf], path: &Path) -> Option<String> {
    if std::env::join_paths([path]).is_err() {
        return Some(UNUSABLE_NAME.to_owned());
    }
    (directories.len() >= MAX_TOOL_DIRECTORIES).then(tool_folders_full)
}

impl AccountsSection {
    pub fn refresh_tools(&mut self, cx: &mut Context<Self>) {
        let path = launch::tool_path(&self.settings(cx).tool_directories, self.discovery);
        cx.emit(AccountsEvent::ToolPath(path.clone()));
        self.agent_list
            .update(cx, |list, cx| list.use_tool_path(path, cx));
    }

    pub fn choose_tool_directory(&mut self, cx: &mut Context<Self>) {
        let chosen = pick_folder(
            "Choose the folder containing your agent CLI or Node.js (npx)",
            cx,
        );
        cx.spawn(async move |view, cx| {
            let chosen = chosen.await;
            if let Err(error) = view.update(cx, |view, cx| view.tool_directory_chosen(chosen, cx)) {
                tracing::debug!(%error, "Workspace closed during tool selection");
            }
        })
        .detach();
    }

    /// What the folder picker answered: a folder, nothing, or why it failed.
    fn tool_directory_chosen(&mut self, chosen: Picked, cx: &mut Context<Self>) {
        match chosen {
            Ok(Some(path)) => self.add_tool_directory(path, cx),
            Ok(None) => {}
            Err(result) => {
                tracing::warn!(result, "Tool folder picker failed");
                self.fail("The folder picker could not open. Try again.", cx);
                cx.notify();
            }
        }
    }

    /// Add `path` to the tool folders, unless it is one already. A new folder past the limit, or
    /// one no search path can hold, is refused with the reason, rather than dropped without a word.
    pub(super) fn add_tool_directory(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        // A folder picked after the quit began: the final save has its copy of the settings.
        if self.closing(cx) {
            return;
        }
        let directories = &self.settings(cx).tool_directories;
        if directories.contains(&path) {
            self.refresh_tools(cx);
            return;
        }
        if let Some(reason) = refusal(directories, &path) {
            tracing::info!(target: "orin::accounts", reason, "tool folder refused");
            self.fail(reason, cx);
            cx.notify();
            return;
        }
        self.edit_settings(cx, |settings| settings.tool_directories.push(path));
        cx.notify();
        self.refresh_tools(cx);
    }

    pub(super) fn remove_tool_directory(&mut self, path: &Path, cx: &mut Context<Self>) {
        // The final save has its copy of the settings already.
        if self.closing(cx) {
            return;
        }
        self.shared
            .as_mut(cx)
            .settings
            .tool_directories
            .retain(|entry| entry != path);
        self.changed(cx);
        self.refresh_tools(cx);
    }

    /// The saved tool folders, each removable, then the button that adds one.
    pub(super) fn tool_folders(&self, cx: &Context<Self>) -> AnyElement {
        let folders = self
            .settings(cx)
            .tool_directories
            .iter()
            .enumerate()
            .map(|(index, path)| self.tool_folder_row(index, path, cx));
        theme::column()
            .gap_2()
            .children(folders)
            .child(gpui::div().flex().child(self.add_tool_folder_button(cx)))
            .into_any_element()
    }

    fn tool_folder_row(&self, index: usize, path: &Path, cx: &Context<Self>) -> Div {
        let colors = theme::colors();
        let shown = orin_process::launch::native_path(path);
        theme::row()
            .h(theme::scaled(30.))
            .gap_2()
            .pl_3()
            .pr_1()
            .rounded(theme::scaled(theme::RADIUS))
            .border_1()
            .border_color(rgb(colors.border))
            .bg(rgb(colors.panel))
            .child(icon(Icon::Folder, colors.walnut))
            .child(theme::clipped(shown.display().to_string()))
            .child(self.remove_folder_button(index, path, cx))
    }

    fn remove_folder_button(&self, index: usize, path: &Path, cx: &Context<Self>) -> AnyElement {
        let remove = path.to_path_buf();
        ControlSpec::new(
            format!("agent-remove-tool-folder-{index}"),
            &self.controls,
            cx,
        )
        .enabled(!self.closing(cx))
        .single_press()
        .tooltip("Remove this tool folder")
        .icon(Icon::Close, move |view, _, cx| {
            view.remove_tool_directory(&remove, cx)
        })
    }

    fn add_tool_folder_button(&self, cx: &Context<Self>) -> AnyElement {
        let full = self.settings(cx).tool_directories.len() >= MAX_TOOL_DIRECTORIES;
        // It opens a folder picker: a double click must not open two.
        ControlSpec::new("agent-add-tool-folder", &self.controls, cx)
            .single_press()
            .enabled(!self.closing(cx) && !full)
            .tooltip(if full {
                "Remove a folder before adding another"
            } else {
                "Add a folder to search for agent tools"
            })
            .icon_text(Icon::Plus, "Add tool folder…", |view, _, cx| {
                view.choose_tool_directory(cx)
            })
    }
}
