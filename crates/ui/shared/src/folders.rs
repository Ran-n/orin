// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/24 11:25:48.314070
//+ Revised: 	2026/11/24 11:25:48.314070
// -----------------------------------------------------------------------------

//! The system's own windows for folders: the picker, and the file manager at a file.
//!
//! Doesn't own: what is done with a chosen folder. Under test a stand-in takes their place
//! (`testing`), since neither can be drawn in a test window.

#[cfg(any(test, feature = "test-support"))]
pub mod testing;

use gpui::{App, PathPromptOptions, Task};
use std::path::{Path, PathBuf};

/// What the picker answered: a folder, nothing when it was cancelled, or why it failed, for the
/// log.
pub type Picked = Result<Option<PathBuf>, String>;

/// Ask for one folder, with `prompt` where the system's picker shows one.
pub fn pick_folder(prompt: &'static str, cx: &App) -> Task<Picked> {
    #[cfg(any(test, feature = "test-support"))]
    if let Some(picked) = testing::picked(cx) {
        return Task::ready(picked);
    }
    let asked = cx.prompt_for_paths(PathPromptOptions {
        files: false,
        directories: true,
        multiple: false,
        prompt: Some(prompt.into()),
    });
    cx.spawn(async move |_| match asked.await {
        Ok(Ok(paths)) => Ok(paths.and_then(|paths| paths.into_iter().next())),
        failed => Err(format!("{failed:?}")),
    })
}

/// Show `path` in the system's file manager.
pub fn show_in_file_manager(path: &Path, cx: &mut App) {
    #[cfg(any(test, feature = "test-support"))]
    if testing::shown(path, cx) {
        return;
    }
    cx.reveal_path(path);
}
