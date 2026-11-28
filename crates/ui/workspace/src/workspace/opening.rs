// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/23 16:59:37.642337
//+ Revised: 	2026/11/28 18:11:08.195425
// -----------------------------------------------------------------------------

//! Opening files and diffs: every way of opening one goes through here, so the conversation
//! tabs, the groups and unsaved edits are treated the same whatever asked for it.

use super::Workspace;
use crate::{regions::strategy, shared::SharedAccess};
use gpui::Context;
use orin_settings::{RegionId, ReviewTab, ViewerMode};
use std::path::{Path, PathBuf};

const OUTSIDE_FOLDER: &str = "That file isn't in the open folder.";

/// A path an agent reported, relative to the open folder `root`: agents name files either way.
/// One named through another spelling of the folder (a link, `..`, a Windows short name) is
/// found by its canonical path.
fn project_path(root: &Path, reported: &Path) -> Option<PathBuf> {
    if reported.is_relative() {
        return Some(reported.to_path_buf());
    }
    inside(root, reported).or_else(|| inside(root, &reported.canonicalize().ok()?))
}

/// `path` relative to `root`, compared as written.
fn inside(root: &Path, path: &Path) -> Option<PathBuf> {
    let native = orin_process::launch::native_path;
    let inside = native(path).strip_prefix(native(root)).ok()?.to_path_buf();
    Some(inside)
}

impl Workspace {
    /// Open `path` in the active group (refused while its file has unsaved edits).
    pub fn select_file(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        let group = self.active_group(cx);
        self.open_in_group(group, path, cx);
    }

    /// Open `path` in `group`, in place of a conversation shown there; `false` when the group's
    /// unsaved edits refused it.
    pub fn open_in_group(&mut self, group: usize, path: PathBuf, cx: &mut Context<Self>) -> bool {
        let code = self.code_view_for(group).clone();
        let open = self.settings(cx).document_file(group) == Some(&path);
        if open && code.read(cx).editor_busy(cx) {
            // Already open with its edits: opening it again only brings it into view.
            self.show_region(RegionId::Documents, cx);
            code.update(cx, |code, cx| code.set_viewer_mode(ViewerMode::File, cx));
        } else {
            code.update(cx, |code, cx| code.select_file(path.clone(), cx));
        }
        let opened = self.settings(cx).document_file(group) == Some(&path);
        if opened && group == 0 {
            self.conversation_tabs.showing = false;
        }
        opened
    }

    /// Open `path` in the editor showing its staged or unstaged changes.
    pub fn open_diff_tab(&mut self, path: PathBuf, mode: ViewerMode, cx: &mut Context<Self>) {
        let group = self.active_group(cx);
        if self.open_in_group(group, path, cx) {
            self.code_view_for(group)
                .clone()
                .update(cx, |code, cx| code.set_viewer_mode(mode, cx));
        }
    }

    /// Show a file an agent reported changing, with its diff, where the layout shows changes.
    pub(super) fn review_change(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        strategy(self.settings(cx).layout.kind).review_change(self, path, cx);
    }

    /// Show a reported file in the review's Changes.
    pub fn review_in_changes(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        self.changes
            .update(cx, |changes, cx| changes.choose(path, cx));
        self.pick_review_tab(ReviewTab::Changes, cx);
    }

    /// Show a reported file's diff in the editor; outside Git, the file itself.
    pub fn review_in_editor(&mut self, reported: &Path, cx: &mut Context<Self>) {
        let model = self.project_model.read(cx);
        let path = model.root().and_then(|root| project_path(root, reported));
        let git = model.git.is_some();
        match path {
            Some(path) if git => self.open_diff_tab(path, ViewerMode::Unstaged, cx),
            Some(path) => self.select_file(path, cx),
            None => {
                tracing::info!(target: "orin::desktop", file = %reported.display(), "the reported file is outside the folder");
                self.fail(OUTSIDE_FOLDER, cx);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::project_path;
    use std::path::{Path, PathBuf};

    #[test]
    fn unit_a_reported_path_is_found_inside_the_folder() {
        let root = std::env::temp_dir().join("orin");
        let inside = project_path(&root, &root.join("src").join("main.rs"));
        assert_eq!(inside, Some(Path::new("src").join("main.rs")));
        let relative = project_path(&root, Path::new("README.md"));
        assert_eq!(relative, Some(PathBuf::from("README.md")));
        assert_eq!(project_path(&root, &std::env::temp_dir()), None);
    }

    #[test]
    fn regression_a_file_named_by_another_spelling_of_the_folder_is_found() {
        // Windows CI reported `RUNNER~1` for a folder whose canonical name is `runneradmin`.
        let files = tempfile::tempdir().unwrap();
        let root = files.path().join("project");
        std::fs::create_dir_all(files.path().join("other")).unwrap();
        std::fs::create_dir_all(&root).unwrap();
        std::fs::write(root.join("c.rs"), "").unwrap();
        let root = root.canonicalize().unwrap();
        let spelled = files
            .path()
            .join("other")
            .join("..")
            .join("project")
            .join("c.rs");
        assert_eq!(project_path(&root, &spelled), Some(PathBuf::from("c.rs")));
    }
}
