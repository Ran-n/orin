/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/17 13:47:18.995576
+ Revised: 	2026/12/27 04:09:35.410107
*/

//! A region header's … menu: for Workbench's sidebar the view it shows, then Move left and
//! Move right, and for the terminal where it docks. The arrow keys reach every entry once it is open,
//! so reordering needs no dragging.

use super::entry::{Entry, Item};
use crate::{
    keymap, regions::Step, shared::SharedAccess, texts::menus as texts,
    texts::regions as region_texts, workspace::Workspace,
};
use gpui::App;
use orin_settings::ConversationView;
use orin_settings::{RegionId, SidebarView, TerminalDock};

/// Each sidebar view's name and the action whose key shows it.
fn view_label(view: SidebarView) -> (&'static str, &'static str) {
    match view {
        SidebarView::Explorer => (region_texts::explorer(), "show_files"),
        SidebarView::SourceControl => (region_texts::source_control(), "show_changes"),
        SidebarView::Agents => (texts::agents(), "show_all_agents"),
    }
}

impl Workspace {
    /// The menu of region `id` in a window `width` logical pixels wide.
    pub(super) fn region_entries(&self, id: RegionId, width: f32, cx: &App) -> Vec<Entry> {
        let arrangement = self.settings(cx).layout.arrangement();
        let dock = arrangement.terminal_dock();
        let docked_below = id == RegionId::Terminal && dock == TerminalDock::Bottom;
        let mut entries = Vec::new();
        if id == RegionId::Sidebar {
            entries.extend(self.view_entries(cx));
            entries.push(Entry::Separator);
        }
        if !docked_below {
            let steps = [-1, 1].map(|by| Step { id, by });
            entries.extend(steps.map(|step| self.step_entry(step, width, cx)));
        }
        if id == RegionId::Terminal {
            entries.push(self.dock_entry(dock, cx));
        }
        if id == RegionId::Conversation {
            entries.push(Entry::Separator);
            entries.push(self.focus_view_entry(cx));
        }
        entries
    }

    /// The focus view, checked while on, with its keys beside it.
    fn focus_view_entry(&self, cx: &App) -> Entry {
        let on = self.settings(cx).agent_chat.conversation_view == ConversationView::Focus;
        let keys = keymap::shortcut_text("toggle_focus_view", cx);
        let item = Item::new(
            "region-menu-focus-view",
            texts::focus_view(),
            |view, _, cx| view.toggle_focus_view(cx),
        );
        Entry::Item(item.checked(on).detail(keys).enabled(!self.closing(cx)))
    }

    /// Moves the terminal from its `current` dock to the other one.
    fn dock_entry(&self, current: TerminalDock, cx: &App) -> Entry {
        let (dock, label) = match current {
            TerminalDock::Bottom => (TerminalDock::Column, texts::dock_right()),
            TerminalDock::Column => (TerminalDock::Bottom, texts::dock_bottom()),
        };
        let item = Item::new("region-menu-dock", label, move |view, _, cx| {
            view.set_terminal_dock(dock, cx)
        });
        Entry::Item(item.enabled(!self.closing(cx)))
    }

    fn view_entries(&self, cx: &App) -> Vec<Entry> {
        let shown = self.settings(cx).layout.workbench.view;
        let closing = self.closing(cx);
        SidebarView::ALL
            .into_iter()
            .map(|view| {
                let (label, action) = view_label(view);
                let keys = keymap::shortcut_text(action, cx);
                let id = format!("region-menu-view-{}", view.key());
                let item = Item::new(id, label, move |workspace, _, cx| {
                    workspace.show_view(view, cx)
                });
                Entry::Item(item.checked(view == shown).detail(keys).enabled(!closing))
            })
            .collect()
    }

    /// Move left for a step of -1, Move right otherwise.
    fn step_entry(&self, step: Step, width: f32, cx: &App) -> Entry {
        let order = self.settings(cx).layout.arrangement().order();
        let possible = self.stepped_order(step, width, cx) != order;
        let (key, label) = if step.by < 0 {
            ("left", texts::move_left())
        } else {
            ("right", texts::move_right())
        };
        let id = format!("region-menu-{key}");
        let item = Item::new(id, label, move |view, window, cx| {
            view.step_region(step, window, cx)
        });
        Entry::Item(item.enabled(possible && !self.closing(cx)))
    }
}
