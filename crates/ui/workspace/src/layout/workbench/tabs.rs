// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 16:03:25.472610
//+ Revised: 	2026/11/25 21:05:28.254539
// -----------------------------------------------------------------------------

//! An editor group's tabs: one per open file, each with × (refused while it has unsaved edits)
//! and a right-click menu, the first group's conversation tabs, and the group's … menu.

mod listeners;

use super::super::tab_look::{
    Edits, Pointer, TabState, close_or_dirty, file_name, strip_tab_box, tab_name,
};
use super::super::tab_strip::{FIRST_GROUP_TABS, SECOND_GROUP_TABS, StripTab};
use crate::{
    assets::Icon,
    controls::{ControlSpec, Emphasis, hint, icon, measured},
    file_icons::file_icon,
    menus::{Menu, MenuPress},
    shared::SharedAccess,
    workspace::Workspace,
};
use gpui::{AnyElement, Context, SharedString, prelude::*};
use listeners::press_tab;
use orin_settings::ViewerMode;
use std::path::Path;

/// What a tab's file shows: the file itself, or its diff.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Content {
    File,
    Changes,
}

/// What a file's tab shows, as the group shows it.
struct TabLook {
    state: TabState,
    /// A diff's title says so.
    content: Content,
    /// Unsaved edits show a dot and keep the tab from closing.
    edits: Edits,
}

/// One file's tab: its group, its file, its element id and what it shows.
struct FileTab<'a> {
    group: usize,
    path: &'a Path,
    id: String,
    look: TabLook,
}

/// A tab's title: its file name, with "(changes)" beside a diff.
fn tab_title(name: String, content: Content) -> String {
    match content {
        Content::Changes => format!("{name} (changes)"),
        Content::File => name,
    }
}

/// A tab's id: its group and project path with forward slashes.
fn tab_id(group: usize, path: &Path) -> String {
    let path = path.to_string_lossy().replace('\\', "/");
    match group {
        0 => format!("editor-tab:{path}"),
        _ => format!("editor-tab-2:{path}"),
    }
}

impl Workspace {
    /// The group's tabs, then (in the first group) the conversation tabs, then its … menu.
    pub(super) fn group_strip_items(&self, group: usize, cx: &Context<Self>) -> Vec<AnyElement> {
        let mut tabs: Vec<StripTab> = self.settings(cx).layout.workbench.groups.tabs[group]
            .iter()
            .map(|path| self.editor_tab(group, path, cx))
            .collect();
        if group == 0 {
            tabs.extend(self.conversation_tab_elements(cx));
        }
        let (strip, id) = match group {
            0 => (&self.tab_strips.first_group, FIRST_GROUP_TABS),
            _ => (&self.tab_strips.second_group, SECOND_GROUP_TABS),
        };
        let mut items = vec![strip.row(id, tabs)];
        let shows_file = self.settings(cx).document_file(group).is_some()
            && !(group == 0 && self.showing_conversation(cx));
        if shows_file {
            items.push(self.group_more_button(group, cx));
        }
        items
    }

    /// A file's tab, here and in the documents region: its icon, name ("(changes)" for a diff), and × or ●.
    pub fn editor_tab(&self, group: usize, path: &Path, cx: &Context<Self>) -> StripTab {
        let tab = FileTab {
            group,
            path,
            id: tab_id(group, path),
            look: self.tab_look(group, path, cx),
        };
        let name = file_name(path);
        let (glyph, color) = file_icon(&name);
        let element = strip_tab_box(SharedString::from(tab.id.clone()), tab.look.state)
            .on_hover(self.hover_listener(tab.id.clone(), cx))
            .tooltip(hint(path.to_string_lossy().replace('\\', "/")))
            .child(icon(glyph, color))
            .child(tab_name(tab_title(name, tab.look.content), tab.look.state))
            .child(self.tab_end(&tab, cx))
            .child(measured(tab.id.clone(), !self.closing(cx), &self.controls));
        StripTab {
            state: tab.look.state,
            element: press_tab(element, &tab, cx).into_any_element(),
            key: tab.id,
        }
    }

    /// The tab's × button, or its dot while the file has unsaved edits and the pointer is elsewhere.
    fn tab_end(&self, tab: &FileTab, cx: &Context<Self>) -> AnyElement {
        let pointer = if self.hovered_tab.as_deref() == Some(tab.id.as_str()) {
            Pointer::Over
        } else {
            Pointer::Away
        };
        close_or_dirty(tab.look.edits, pointer, self.close_tab_button(tab, cx))
    }

    /// What the tab shows: whether it is the open one, whether it shows a diff, and whether its
    /// file has unsaved edits.
    fn tab_look(&self, group: usize, path: &Path, cx: &Context<Self>) -> TabLook {
        let settings = self.settings(cx);
        let shown = settings.document_file(group).map(|open| open.as_path()) == Some(path);
        let open = shown
            && self.group_on_screen(group, cx)
            && !(group == 0 && self.showing_conversation(cx));
        let changes = shown && settings.document_mode(group) != ViewerMode::File;
        let code = self.code_view_for(group).read(cx);
        // Unsaved edits show even while a conversation or the other group covers the file.
        let dirty = shown
            && code
                .editor
                .as_ref()
                .is_some_and(|editor| editor.read(cx).dirty());
        TabLook {
            state: TabState::from(open),
            content: if changes {
                Content::Changes
            } else {
                Content::File
            },
            edits: if dirty { Edits::Unsaved } else { Edits::Saved },
        }
    }

    /// Whether `group`'s document is drawn: a layout without editor groups draws the active one's.
    fn group_on_screen(&self, group: usize, cx: &Context<Self>) -> bool {
        self.has_editor(cx) || group == self.active_group(cx)
    }

    fn close_tab_button(&self, tab: &FileTab, cx: &Context<Self>) -> AnyElement {
        let FileTab { group, path, .. } = *tab;
        let target = path.to_path_buf();
        let dirty = tab.look.edits == Edits::Unsaved;
        ControlSpec::new(format!("close-{}", tab_id(group, path)), &self.controls, cx)
            .single_press()
            .enabled(!dirty && !self.closing(cx))
            .tooltip(if dirty {
                "Save or reload before closing"
            } else {
                "Close"
            })
            .icon(Icon::Close, move |view, _, cx| {
                cx.stop_propagation();
                view.close_editor_tab(group, target.clone(), cx)
            })
    }

    /// The group's … menu (Save, Undo, Redo, Reload, and the splits); it focuses the group.
    fn group_more_button(&self, group: usize, cx: &Context<Self>) -> AnyElement {
        let id = self
            .code_view_for(group)
            .read(cx)
            .control_id("editor-actions");
        let anchor: &'static str = if group == 0 {
            "editor-actions"
        } else {
            "editor-actions-2"
        };
        ControlSpec::new(id, &self.controls, cx)
            .enabled(!self.closing(cx))
            .emphasis(Emphasis::Ghost)
            .tooltip("Editor actions")
            .icon(Icon::More, move |view, window, cx| {
                view.focus_group(group, cx);
                view.toggle_menu(MenuPress::new(Menu::Editor, anchor), window, cx)
            })
    }
}
