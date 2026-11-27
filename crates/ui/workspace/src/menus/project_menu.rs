// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 13:47:18.927361
//+ Revised: 	2026/11/25 19:51:10.839203
// -----------------------------------------------------------------------------

//! The title bar's project menu: the recent folders, Open Folder… and Close Folder.

use super::entry::{Entry, Item};
use crate::{controls::Availability, keymap, shared::SharedAccess, workspace::Workspace};
use gpui::App;
use std::path::Path;

const ALREADY_OPEN: &str = "This folder is open.";

fn recent_item(
    index: usize,
    path: &Path,
    openable: Availability,
    blocked: Option<&'static str>,
) -> Entry {
    let open = path.to_path_buf();
    let item = Item::new(
        format!("project-menu-recent-{index}"),
        folder_name(path),
        move |view, _, cx| view.open_project(open.clone(), cx),
    );
    Entry::Item(
        item.detail(path.parent().map(|parent| parent.display().to_string()))
            .enabled(openable)
            .tooltip(blocked),
    )
}

fn folder_name(path: &Path) -> String {
    path.file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.display().to_string())
}

impl Workspace {
    pub(super) fn project_entries(&self, cx: &App) -> Vec<Entry> {
        let openable = Availability::from(self.can_open_project(cx));
        let blocked = self.project_switch_blocked(cx);
        let mut entries = self.recent_entries(openable, blocked, cx);
        entries.extend(self.folder_actions(openable, blocked, cx));
        entries
    }

    /// Open Folder, and Close Folder while a folder is open.
    fn folder_actions(
        &self,
        openable: Availability,
        blocked: Option<&'static str>,
        cx: &App,
    ) -> Vec<Entry> {
        let mut entries = vec![Entry::Item(Self::open_item(openable, blocked, cx))];
        if self.project_model.read(cx).project.is_some() {
            entries.push(Entry::Item(Self::close_item(openable, blocked)));
        }
        entries
    }

    fn open_item(openable: Availability, blocked: Option<&'static str>, cx: &App) -> Item {
        Item::new("project-menu-open", "Open Folder…", |view, window, cx| {
            view.pick_project(window, cx)
        })
        .detail(keymap::shortcut_text("open_project", cx))
        .enabled(openable)
        .tooltip(blocked)
    }

    fn close_item(openable: Availability, blocked: Option<&'static str>) -> Item {
        Item::new("project-menu-close", "Close Folder", |view, _, cx| {
            view.close_project(cx)
        })
        .enabled(openable)
        .tooltip(blocked)
    }

    /// The recent folders, under a label, when there are any.
    fn recent_entries(
        &self,
        openable: Availability,
        blocked: Option<&'static str>,
        cx: &App,
    ) -> Vec<Entry> {
        let recent = &self.settings(cx).recent_projects;
        if recent.is_empty() {
            return Vec::new();
        }
        let mut entries = vec![Entry::Label("Recent".into())];
        entries.extend(recent.iter().enumerate().map(|(index, path)| {
            if self.is_open(path, cx) {
                return recent_item(index, path, Availability::Disabled, Some(ALREADY_OPEN));
            }
            recent_item(index, path, openable, blocked)
        }));
        entries.push(Entry::Separator);
        entries
    }
}

#[cfg(test)]
mod tests {
    use super::{folder_name, recent_item};
    use crate::{controls::Availability, menus::entry::Entry};
    use std::path::Path;

    #[test]
    fn unit_a_recent_folder_is_named_by_its_last_part() {
        assert_eq!(folder_name(Path::new("/work/orin")), "orin");
        assert_eq!(
            folder_name(Path::new("/")),
            "/",
            "a root has no name to show"
        );
    }

    #[test]
    fn regression_a_recent_folder_that_cannot_open_now_is_not_choosable() {
        let path = Path::new("/work/orin");
        let blocked = recent_item(0, path, Availability::Disabled, Some("Orin is closing."));
        assert!(
            !blocked.choosable(),
            "a blocked switch can't be picked from the keyboard"
        );
        let open = recent_item(0, path, Availability::Enabled, None);
        assert!(open.choosable());
        assert!(matches!(open, Entry::Item(_)));
    }
}
