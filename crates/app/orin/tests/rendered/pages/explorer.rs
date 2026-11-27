// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 20:07:31.211173
//+ Revised: 	2026/11/18 20:07:31.211173
// -----------------------------------------------------------------------------

//! The review's Files tab: the project tree, its folders and its files.

use anyhow::Result;
use serde_json::Value;

use crate::rendered::{driver::AppDriver, state::has_control};

pub struct Explorer<'a> {
    pub(super) app: &'a mut AppDriver,
}

impl Explorer<'_> {
    /// The review's Files tab, whichever tab was open.
    pub fn show_files(&mut self) -> Result<Value> {
        self.app.click("review-tab-files")?;
        self.app
            .wait_for("the Files tab", |state| state["open_review_tab"] == "files")
    }

    /// Show the row of `path` (relative to the project, `/`-separated): switch to the Files tab
    /// when another tab is open, and open the folders above it. Folders are listed off the UI
    /// thread, so each one's rows are waited for.
    pub fn reveal(&mut self, path: &str) -> Result<Value> {
        let top = top_level_row(path);
        if !has_control(&self.app.state()?, &top) {
            self.app.click("review-tab-files")?;
        }
        self.app
            .wait_for("listed project", |state| has_control(state, &top))?;
        for (folder, child) in ancestors(path) {
            if !has_control(&self.app.state()?, &child) {
                self.app.click(&folder)?;
            }
            self.app
                .wait_for("expanded folder", |state| has_control(state, &child))?;
        }
        self.app.state()
    }

    /// Click the file at `path` and wait for it to be the open file, with its text read.
    pub fn open(&mut self, path: &str) -> Result<Value> {
        self.reveal(path)?;
        self.app.click(&file_row(path))?;
        self.app.wait_for("opened file", |state| {
            state["selected_file"]
                .as_str()
                .is_some_and(|file| file.ends_with(path))
                && state["editor_text"].is_string()
        })
    }

    /// Click a folder's row (`folder` relative to the project), opening or closing it.
    pub fn toggle_folder(&mut self, folder: &str) -> Result<()> {
        self.app.click(&format!("folder:{folder}"))
    }

    /// Wait until the file row of `path` is no longer listed.
    pub fn wait_without_file(&mut self, path: &str) -> Result<Value> {
        let row = file_row(path);
        self.app
            .wait_for("unlisted file", |state| !has_control(state, &row))
    }
}

pub(crate) fn file_row(path: &str) -> String {
    format!("file:{path}")
}

/// The row of the top-level entry `path` lies in: its folder, or the file itself.
pub(crate) fn top_level_row(path: &str) -> String {
    match path.split_once('/') {
        Some((folder, _)) => format!("folder:{folder}"),
        None => file_row(path),
    }
}

/// Each folder above `path`, outermost first, with the row inside it that leads to `path`.
pub(crate) fn ancestors(path: &str) -> Vec<(String, String)> {
    let parts: Vec<&str> = path.split('/').collect();
    (1..parts.len())
        .map(|depth| {
            let folder = parts[..depth].join("/");
            let inner = parts[..=depth].join("/");
            let child = if depth + 1 == parts.len() {
                file_row(&inner)
            } else {
                format!("folder:{inner}")
            };
            (format!("folder:{folder}"), child)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_top_level_file_is_its_own_row() {
        assert_eq!(top_level_row("README.md"), "file:README.md");
    }

    #[test]
    fn a_nested_file_lies_in_its_top_folder() {
        assert_eq!(top_level_row("src/main.rs"), "folder:src");
    }

    #[test]
    fn a_top_level_file_has_no_folder_to_open() {
        assert!(ancestors("README.md").is_empty());
    }

    #[test]
    fn each_folder_above_a_file_leads_to_the_next_row() {
        assert_eq!(
            ancestors("src/ui/main.rs"),
            [
                ("folder:src".to_owned(), "folder:src/ui".to_owned()),
                ("folder:src/ui".to_owned(), "file:src/ui/main.rs".to_owned()),
            ]
        );
    }
}
