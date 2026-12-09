// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/24 11:25:48.314070
//+ Revised: 	2026/11/30 03:59:41.476146
// -----------------------------------------------------------------------------

//! The system's own windows for files and folders: the pickers, and the file manager at a file.
//!
//! Doesn't own: what is done with a chosen path. Under test a stand-in takes their place
//! (`testing`), since none can be drawn in a test window; the UI test driver, which runs the real
//! app with its window hidden, names the next answer instead ([`answer_next_pick`]).

#[cfg(any(test, feature = "test-support"))]
pub mod testing;

use gpui::{App, Global, PathPromptOptions, Task};
use std::{
    cell::RefCell,
    path::{Path, PathBuf},
};

/// What the picker answered: a folder, nothing when it was cancelled, or why it failed, for the
/// log.
pub type Picked = Result<Option<PathBuf>, String>;

/// Ask for one folder, with `prompt` where the system's picker shows one.
pub fn pick_folder(prompt: &'static str, cx: &App) -> Task<Picked> {
    pick(Kind::Folder, prompt, cx)
}

/// Ask for one file, with `prompt` where the system's picker shows one.
pub fn pick_file(prompt: &'static str, cx: &App) -> Task<Picked> {
    pick(Kind::File, prompt, cx)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    File,
    Folder,
}

fn pick(kind: Kind, prompt: &'static str, cx: &App) -> Task<Picked> {
    #[cfg(any(test, feature = "test-support"))]
    if let Some(picked) = testing::picked(cx) {
        return Task::ready(picked);
    }
    if let Some(path) = cx
        .try_global::<DriverAnswer>()
        .and_then(|answer| answer.0.borrow_mut().take())
    {
        return Task::ready(Ok(Some(path)));
    }
    let asked = cx.prompt_for_paths(PathPromptOptions {
        files: kind == Kind::File,
        directories: kind == Kind::Folder,
        multiple: false,
        prompt: Some(prompt.into()),
    });
    cx.spawn(async move |_| match asked.await {
        Ok(Ok(paths)) => Ok(paths.and_then(|paths| paths.into_iter().next())),
        failed => Err(format!("{failed:?}")),
    })
}

/// The answer the UI test driver gave the next picker.
struct DriverAnswer(RefCell<Option<PathBuf>>);

impl Global for DriverAnswer {}

/// Have the next picker answer `path` without opening, for the UI test driver: the system's picker
/// can't be drawn or answered in a window that isn't on screen.
pub fn answer_next_pick(path: PathBuf, cx: &mut App) {
    cx.set_global(DriverAnswer(RefCell::new(Some(path))));
}

/// Show `path` in the system's file manager.
pub fn show_in_file_manager(path: &Path, cx: &mut App) {
    #[cfg(any(test, feature = "test-support"))]
    if testing::shown(path, cx) {
        return;
    }
    cx.reveal_path(path);
}

#[cfg(test)]
mod tests {
    use super::{answer_next_pick, pick_file};
    use gpui::TestAppContext;
    use std::path::PathBuf;

    #[gpui::test]
    async fn component_the_driver_s_answer_is_taken_by_the_next_picker_once(
        cx: &mut TestAppContext,
    ) {
        let path = PathBuf::from("C:/pictures/face.png");
        cx.update(|cx| answer_next_pick(path.clone(), cx));
        let first = cx.update(|cx| pick_file("Choose picture", cx)).await;
        assert_eq!(first, Ok(Some(path)));
        let taken = cx.update(|cx| {
            cx.try_global::<super::DriverAnswer>()
                .is_some_and(|answer| answer.0.borrow().is_none())
        });
        assert!(taken, "the answer is used once");
    }
}
