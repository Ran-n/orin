// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 20:07:32.557137
//+ Revised: 	2026/11/23 16:00:46.153364
// -----------------------------------------------------------------------------

//! The open file in the review: its tab, its view (the file or a Git diff), and the Markdown preview.

use anyhow::Result;
use serde_json::Value;

use crate::rendered::{driver::AppDriver, state::has_control};

pub struct Viewer<'a> {
    pub(super) app: &'a mut AppDriver,
}

/// What the review shows of the open file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum View {
    /// The file itself, in the editor.
    File,
    /// What is changed in the working tree and not staged.
    Unstaged,
    /// What is staged for the next commit.
    Staged,
}

impl View {
    /// The name the driver reports as `viewer_mode`, and the end of its button's id.
    pub fn name(self) -> &'static str {
        match self {
            Self::File => "file",
            Self::Unstaged => "unstaged",
            Self::Staged => "staged",
        }
    }
}

impl Viewer<'_> {
    /// Click the view's button and wait for the review to show it.
    pub fn show(&mut self, view: View) -> Result<Value> {
        self.app.click(&format!("view-{}", view.name()))?;
        self.app
            .wait_for("view change", |state| state["viewer_mode"] == view.name())
    }

    /// Wait until the shown diff or file text holds every one of `lines`.
    pub fn wait_for_text(&mut self, lines: &[&str]) -> Result<Value> {
        self.app.wait_for("viewer text", |state| {
            state["viewer_text"]
                .as_str()
                .is_some_and(|text| lines.iter().all(|line| text.contains(line)))
        })
    }

    /// Wait until the editor has read the file and highlighted it: its colours arrived, its
    /// language is in the status bar and the file has a tab.
    pub fn wait_highlighted(&mut self, path: &str, holding: &str) -> Result<Value> {
        let tab = format!("close-editor-tab:{path}");
        self.app
            .wait_for("highlighted source with its language", |state| {
                state["editor_text"]
                    .as_str()
                    .is_some_and(|text| text.contains(holding))
                    && state["colours_settled"] == true
                    && has_control(state, "status-language")
                    && has_control(state, &tab)
            })
    }

    /// The tab's ×: closes the file, as a VS Code editor tab closes.
    pub fn close_tab(&mut self, path: &str) -> Result<Value> {
        self.app.click(&format!("close-editor-tab:{path}"))?;
        self.app
            .wait_for("file closed", |state| state["selected_file"].is_null())
    }

    /// The Markdown file's preview button, waiting for the rendered preview.
    pub fn preview(&mut self) -> Result<Value> {
        self.app.click("markdown-preview-toggle")?;
        self.app
            .wait_for("rendered preview", |state| state["previewing"] == true)
    }

    /// The preview button again, back to the Markdown source.
    pub fn show_source(&mut self) -> Result<Value> {
        self.app.click("markdown-preview-toggle")?;
        self.app
            .wait_for("Markdown source", |state| state["previewing"] == false)
    }
}

#[cfg(test)]
mod tests {
    use super::View;

    #[test]
    fn each_view_has_the_name_the_driver_reports() {
        assert_eq!(
            [View::File, View::Unstaged, View::Staged].map(View::name),
            ["file", "unstaged", "staged"]
        );
    }
}
