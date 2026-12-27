/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/17 13:47:18.927361
+ Revised: 	2026/12/27 04:09:35.130295
*/

//! The title bar's project menu: the other open projects, the recent folders, Open Folder… and Close Folder.

use super::entry::{Entry, Item};
use crate::{
    controls::Availability, keymap, shared::SharedAccess, texts::menus as texts,
    workspace::Blocked, workspace::Workspace,
};
use gpui::App;
use std::path::Path;

fn recent_item(
    index: usize,
    path: &Path,
    openable: Availability,
    blocked: Option<String>,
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

/// An open project that isn't the one shown.
fn open_project_item(
    index: usize,
    path: &Path,
    openable: Availability,
    blocked: Option<String>,
) -> Entry {
    let show = path.to_path_buf();
    let item = Item::new(
        format!("project-menu-show-{index}"),
        folder_name(path),
        move |view, _, cx| view.open_project(show.clone(), cx),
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
        let mut entries = self.open_entries(openable, blocked, cx);
        entries.extend(self.recent_entries(openable, blocked, cx));
        entries.extend(self.folder_actions(openable, blocked, cx));
        entries
    }

    /// Open Folder, and Close Folder while a folder is open.
    fn folder_actions(
        &self,
        openable: Availability,
        blocked: Option<Blocked>,
        cx: &App,
    ) -> Vec<Entry> {
        let mut entries = vec![Entry::Item(Self::open_item(openable, blocked, cx))];
        if self.project_model.read(cx).project.is_some() {
            let blocked = self.project_close_blocked(cx);
            let closable = Availability::from(blocked.is_none());
            entries.push(Entry::Item(Self::close_item(closable, blocked)));
        }
        entries
    }

    fn open_item(openable: Availability, blocked: Option<Blocked>, cx: &App) -> Item {
        Item::new(
            "project-menu-open",
            texts::open_folder(),
            |view, window, cx| view.pick_project(window, cx),
        )
        .detail(keymap::shortcut_text("open_project", cx))
        .enabled(openable)
        .tooltip(blocked.map(Blocked::text))
    }

    fn close_item(openable: Availability, blocked: Option<Blocked>) -> Item {
        Item::new(
            "project-menu-close",
            texts::close_folder(),
            |view, _, cx| view.close_project(cx),
        )
        .enabled(openable)
        .tooltip(blocked.map(Blocked::text))
    }

    /// The open projects besides the one shown, under a label, when there are any.
    fn open_entries(
        &self,
        openable: Availability,
        blocked: Option<Blocked>,
        cx: &App,
    ) -> Vec<Entry> {
        let open = self.settings(cx).open_projects.iter().enumerate();
        let others: Vec<Entry> = open
            .filter(|(_, project)| !self.is_open(&project.path, cx))
            .map(|(index, project)| {
                open_project_item(index, &project.path, openable, blocked.map(Blocked::text))
            })
            .collect();
        if others.is_empty() {
            return others;
        }
        let label = std::iter::once(Entry::Label(texts::open_projects().into()));
        label.chain(others).chain([Entry::Separator]).collect()
    }

    /// The recent folders not listed as open already, under a label, when there are any.
    fn recent_entries(
        &self,
        openable: Availability,
        blocked: Option<Blocked>,
        cx: &App,
    ) -> Vec<Entry> {
        let settings = self.settings(cx);
        let recent: Vec<(usize, &std::path::PathBuf)> = settings
            .recent_projects
            .iter()
            .enumerate()
            .filter(|(_, path)| self.is_open(path, cx) || !settings.is_project_open(path))
            .collect();
        if recent.is_empty() {
            return Vec::new();
        }
        let mut entries = vec![Entry::Label(texts::recent().into())];
        entries.extend(recent.into_iter().map(|(index, path)| {
            if self.is_open(path, cx) {
                return recent_item(
                    index,
                    path,
                    Availability::Disabled,
                    Some(texts::already_open().to_owned()),
                );
            }
            recent_item(index, path, openable, blocked.map(Blocked::text))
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
        let blocked = recent_item(
            0,
            path,
            Availability::Disabled,
            Some("Orin is closing.".into()),
        );
        assert!(
            !blocked.choosable(),
            "a blocked switch can't be picked from the keyboard"
        );
        let open = recent_item(0, path, Availability::Enabled, None);
        assert!(open.choosable());
        assert!(matches!(open, Entry::Item(_)));
    }
}
