/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/01 05:58:35.375573
+ Revised: 	2026/12/02 16:35:31.481909
*/

//! The chat windows open, each by the folder of the chat it shows.

use super::ChatWindow;
use gpui::{WindowHandle, WindowId};
use std::path::{Path, PathBuf};

#[derive(Default)]
pub struct ChatWindows {
    open: Vec<(PathBuf, WindowHandle<ChatWindow>)>,
}

impl ChatWindows {
    pub fn insert(&mut self, folder: PathBuf, window: WindowHandle<ChatWindow>) {
        self.open.push((folder, window));
    }

    /// Forget the window of the chat in `folder`, handing it back to be closed.
    pub fn remove(&mut self, folder: &Path) -> Option<WindowHandle<ChatWindow>> {
        let index = self.open.iter().position(|(open, _)| open == folder)?;
        Some(self.open.remove(index).1)
    }

    /// The window of the chat in `folder`.
    pub fn window_of(&self, folder: &Path) -> Option<WindowHandle<ChatWindow>> {
        let found = self.open.iter().find(|(open, _)| open == folder);
        found.map(|(_, window)| *window)
    }

    /// The folder of the chat the window `id` shows, when it is a chat window.
    pub fn folder_of(&self, id: WindowId) -> Option<&Path> {
        let found = self
            .open
            .iter()
            .find(|(_, window)| window.window_id() == id);
        found.map(|(folder, _)| folder.as_path())
    }

    /// Each window with its chat's folder, in the order they opened.
    pub fn iter(&self) -> impl Iterator<Item = (&Path, WindowHandle<ChatWindow>)> {
        self.open
            .iter()
            .map(|(folder, window)| (folder.as_path(), *window))
    }
}
