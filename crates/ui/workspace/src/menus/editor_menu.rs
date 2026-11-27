// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 12:25:44.296340
//+ Revised: 	2026/11/25 19:51:10.673011
// -----------------------------------------------------------------------------

//! The editor's menu: save, undo, redo and reload for the open file, and in Workbench the
//! two ways to split the editor.

use super::entry::{Entry, Item};
use crate::{
    code_view::CodeView,
    controls::Availability,
    keymap::{self, KeyStyle},
    shared::SharedAccess,
    workspace::Workspace,
};
use gpui::{Context, Window};
use orin_settings::{SplitDirection, ViewerMode};

/// One split command: its row, the shortcut shown beside it, and the way it splits the editor.
struct SplitCommand {
    id: &'static str,
    label: &'static str,
    shortcut: Option<String>,
    direction: SplitDirection,
}

/// The row of a split command, which splits the active editor when it is enabled.
fn split_item(command: SplitCommand, availability: Availability) -> Entry {
    let direction = command.direction;
    let item = Item::new(command.id, command.label, move |view, _, cx| {
        view.split_editor(direction, cx)
    });
    Entry::Item(item.detail(command.shortcut).enabled(availability))
}

/// What an editor command does to the open file.
type Command = fn(&mut CodeView, &mut Context<CodeView>);

/// The editor's own key for a command, in GPUI's form: the editor answers to Cmd as to Ctrl.
#[derive(Clone, Copy)]
struct EditingKey {
    mac: &'static str,
    others: &'static str,
}

impl EditingKey {
    /// The key as it is shown in `style`.
    fn text(self, style: KeyStyle) -> String {
        let key = match style {
            KeyStyle::Mac => self.mac,
            KeyStyle::Words => self.others,
        };
        keymap::label_for(key, style)
    }
}

/// One row of the menu: what it is called and what it runs.
struct EditorCommand {
    id: &'static str,
    label: &'static str,
    shortcut: Option<EditingKey>,
    run: Command,
}

/// The menu's rows, top to bottom.
const COMMANDS: [EditorCommand; 4] = [
    EditorCommand {
        id: "editor-save",
        label: "Save",
        shortcut: Some(EditingKey {
            mac: "cmd-s",
            others: "ctrl-s",
        }),
        run: CodeView::save_editor,
    },
    EditorCommand {
        id: "editor-undo",
        label: "Undo",
        shortcut: Some(EditingKey {
            mac: "cmd-z",
            others: "ctrl-z",
        }),
        run: CodeView::undo_edit,
    },
    EditorCommand {
        id: "editor-redo",
        label: "Redo",
        shortcut: Some(EditingKey {
            mac: "cmd-y",
            others: "ctrl-y",
        }),
        run: CodeView::redo_edit,
    },
    EditorCommand {
        id: "editor-reload",
        label: "Reload from disk",
        shortcut: None,
        run: CodeView::reload_editor,
    },
];

impl Workspace {
    pub(super) fn editor_entries(&self, cx: &Context<Self>) -> Vec<Entry> {
        let available = self.editor_commands_available(cx);
        let rows = COMMANDS.iter().zip(available);
        let mut entries: Vec<Entry> = rows
            .map(|(command, available)| {
                let run = command.run;
                let item = Item::new(command.id, command.label, move |view, window, cx| {
                    view.run_editor_command(run, window, cx)
                });
                let enabled = available && !self.closing(cx);
                let shortcut = command.shortcut.map(|key| key.text(KeyStyle::current()));
                Entry::Item(item.detail(shortcut).enabled(enabled))
            })
            .collect();
        if self.has_editor(cx) {
            entries.push(Entry::Separator);
            entries.extend(self.split_entries(cx));
        }
        entries
    }

    /// Split right and Split down, while there is one group with a file open.
    fn split_entries(&self, cx: &Context<Self>) -> [Entry; 2] {
        let availability = Availability::from(self.can_split_editor(cx));
        let right = SplitCommand {
            id: "editor-split-right",
            label: "Split right",
            shortcut: keymap::shortcut_text("split_editor_right", cx),
            direction: SplitDirection::Right,
        };
        let down = SplitCommand {
            id: "editor-split-down",
            label: "Split down",
            shortcut: None,
            direction: SplitDirection::Down,
        };
        [
            split_item(right, availability),
            split_item(down, availability),
        ]
    }

    /// Whether each of `COMMANDS` can run now, in the same order.
    fn editor_commands_available(&self, cx: &Context<Self>) -> [bool; 4] {
        let code = self.active_code(cx).read(cx);
        let editor = code.editor.as_ref().map(|editor| editor.read(cx));
        let editing = !code.previewing_markdown(cx) && code.viewer_mode(cx) == ViewerMode::File;
        let saving = editor.is_some_and(|editor| editor.saving);
        let can_save = editing && editor.is_some_and(|editor| editor.dirty()) && !saving;
        let can_undo = editing && editor.is_some_and(|editor| editor.buffer().can_undo());
        let can_redo = editing && editor.is_some_and(|editor| editor.buffer().can_redo());
        let can_reload = code.open_file(cx).is_some() && !saving;
        [can_save, can_undo, can_redo, can_reload]
    }

    /// Run the command, then hand the keyboard back to the editor the menu took it from.
    fn run_editor_command(
        &mut self,
        command: Command,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let code = self.active_code(cx).clone();
        code.update(cx, command);
        if let Some(editor) = &code.read(cx).editor {
            window.focus(&editor.read(cx).focus);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{COMMANDS, KeyStyle};

    fn shown(style: KeyStyle) -> Vec<String> {
        let keys = COMMANDS.iter().filter_map(|command| command.shortcut);
        keys.map(|key| key.text(style)).collect()
    }

    #[test]
    fn regression_the_menu_shows_each_platforms_own_keys() {
        // Windows' keys were written into the menu, on macOS too.
        assert_eq!(shown(KeyStyle::Mac), ["⌘S", "⌘Z", "⌘Y"]);
        assert_eq!(shown(KeyStyle::Words), ["Ctrl+S", "Ctrl+Z", "Ctrl+Y"]);
    }
}
