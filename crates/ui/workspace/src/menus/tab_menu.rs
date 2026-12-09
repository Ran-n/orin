// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 00:13:05.135564
//+ Revised: 	2026/11/26 15:30:46.240513
// -----------------------------------------------------------------------------

//! An editor tab's right-click menu: split it right or down, mention it in the agent's message, or
//! close it. The splits are greyed while two groups are open (at most two), Close while the tab
//! holds unsaved edits, and the mention while no agent session is open.

use super::entry::{Entry, Item};
use crate::{controls::Availability, shared::SharedAccess, workspace::Workspace};
use gpui::Context;
use orin_settings::SplitDirection;
use std::path::{Path, PathBuf};

/// One split command of the menu: its row, and the way it splits the tab's file.
struct TabSplit {
    id: &'static str,
    label: &'static str,
    direction: SplitDirection,
}

/// The menu's split commands, top to bottom.
const SPLITS: [TabSplit; 2] = [
    TabSplit {
        id: "tab-split-right",
        label: "Split right",
        direction: SplitDirection::Right,
    },
    TabSplit {
        id: "tab-split-down",
        label: "Split down",
        direction: SplitDirection::Down,
    },
];

/// The two split commands for a tab's file, which need a split to be possible.
fn tab_split_entries(path: &Path, availability: Availability) -> Vec<Entry> {
    SPLITS
        .iter()
        .map(|split| split_entry(path, split, availability))
        .collect()
}

/// Close the tab, which is refused while its file has unsaved edits.
fn close_entry(group: usize, path: &Path, availability: Availability) -> Entry {
    let target = path.to_path_buf();
    let close = Item::new("tab-close", "Close", move |view, _, cx| {
        view.close_editor_tab(group, target.clone(), cx)
    });
    Entry::Item(close.enabled(availability))
}

/// Split the tab's file into a new group as `split` says, when a split is possible.
fn split_entry(path: &Path, split: &TabSplit, availability: Availability) -> Entry {
    let target = path.to_path_buf();
    let direction = split.direction;
    let item = Item::new(split.id, split.label, move |view, _, cx| {
        view.split_tab(target.clone(), direction, cx)
    });
    Entry::Item(item.enabled(availability))
}

impl Workspace {
    /// `None` once the tab is no longer open in `group`.
    pub(super) fn tab_entries(
        &self,
        group: usize,
        path: &Path,
        cx: &Context<Self>,
    ) -> Option<Vec<Entry>> {
        let tabs = self.settings(cx).layout.workbench.groups.tabs.get(group)?;
        if !tabs.iter().any(|tab| tab == path) {
            return None;
        }
        let closing = self.closing(cx);
        // Only a layout with editor groups can show a second one.
        let can_split = self.has_editor(cx)
            && self.settings(cx).layout.workbench.groups.split.is_none()
            && !closing;
        let dirty = self.tab_is_dirty(group, path, cx);
        let mut entries = tab_split_entries(path, Availability::from(can_split));
        entries.push(self.mention_entry(path, cx));
        entries.push(Entry::Separator);
        entries.push(close_entry(
            group,
            path,
            Availability::from(!dirty && !closing),
        ));
        Some(entries)
    }

    /// Show `path` in the first group, then move it into a new group.
    fn split_tab(&mut self, path: PathBuf, direction: SplitDirection, cx: &mut Context<Self>) {
        if self.settings(cx).document_file(0) != Some(&path) {
            self.open_in_group(0, path, cx);
        }
        self.split_editor(direction, cx);
    }

    fn tab_is_dirty(&self, group: usize, path: &Path, cx: &Context<Self>) -> bool {
        let open = self.settings(cx).document_file(group).map(PathBuf::as_path) == Some(path);
        let code = self.code_view_for(group).read(cx);
        open && code
            .editor
            .as_ref()
            .is_some_and(|editor| editor.read(cx).dirty())
    }
}
