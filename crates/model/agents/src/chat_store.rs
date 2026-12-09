/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/01 05:32:28.901834
+ Revised: 	2026/12/02 16:35:23.541196
*/

//! Where plain chats work: `<data>/chats/orin-<pid>/<number>/`, a folder of their own that
//! belongs to no project, so an engine has somewhere to run and nothing of a project to change.
//!
//! A chat's folder is made as its engine starts and deleted once the engine has ended; the
//! process's folder goes when Orin quits, and a start deletes the folders a crashed Orin left.
//! Doesn't own: when a chat starts or ends (the agent list) or when a quit runs (the shutdown).

#[cfg(test)]
mod tests;

use crate::process_folders::{
    create_private, is_running, process_folder_in, remove_folder, sweep_in,
};
use std::{
    io,
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};

/// The folder of Orin's data folder that holds the chats.
const CHATS: &str = "chats";
/// What the sweep calls the folders it deletes, in its log lines.
const KIND: &str = "chat";
/// The number the next chat's folder is named with.
static NEXT_CHAT: AtomicU64 = AtomicU64::new(1);

/// `<data>/chats`, where the system keeps Orin's data; `None` when it has no such folder.
pub fn system_root() -> Option<PathBuf> {
    directories::ProjectDirs::from("com", "Breren", "Orin")
        .map(|dirs| dirs.data_local_dir().join(CHATS))
}

/// This Orin process's folder of chats under `root`.
pub fn process_folder(root: &Path) -> PathBuf {
    process_folder_in(root, std::process::id())
}

/// A new chat's folder under `root`, not made yet: the next number in this process's folder.
pub fn new_chat_folder(root: &Path) -> PathBuf {
    let number = NEXT_CHAT.fetch_add(1, Ordering::Relaxed);
    process_folder(root).join(number.to_string())
}

/// Make a chat's folder and those above it, readable by the current user only on Linux and macOS.
pub fn create(folder: &Path) -> io::Result<()> {
    create_private(folder)
}

/// Delete a chat's folder and what its engine left in it; one already gone is no error.
pub fn remove(folder: &Path) -> io::Result<()> {
    remove_folder(folder)
}

/// Delete the chat folders that Orin processes no longer running left under `root`; returns how
/// many went. No chat yet, so no `root`, is no error.
pub fn sweep_leftovers(root: &Path) -> io::Result<usize> {
    sweep_leftovers_in(root, is_running)
}

fn sweep_leftovers_in(root: &Path, running: impl Fn(u32) -> bool) -> io::Result<usize> {
    match sweep_in(root, running, KIND) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(0),
        other => other,
    }
}
