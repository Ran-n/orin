/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 16:35:20.594539
+ Revised: 	2026/12/27 04:03:59.907278
*/

//! Naming a session by hand: its title turns into a one-line field in place, where Enter keeps
//! the name, and Escape or a press elsewhere keeps the old one. A blank name goes back to the
//! automatic one (the agent's own title, else the first message).
//!
//! Doesn't own: the order of names (`AgentSnapshot::task_title`) or the menu that offers Rename
//! (`orin-ui-workspace` `menus/agent_row_menu.rs`).

use super::AgentList;
use crate::{
    editor::{EditorAction, TextEditor},
    shell_data::RenameSpot,
    theme,
};
use gpui::{
    AnyElement, Context, Entity, EntityId, KeyDownEvent, Subscription, Window, div, prelude::*,
};
use orin_agents::TASK_TITLE_LENGTH;

/// How the field was left.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Leave {
    /// Enter: the typed name is the session's.
    Keep,
    /// Escape or a press elsewhere: the old name stays.
    Cancel,
}

/// The session being renamed, the field, and what it listens to.
pub(super) struct Renaming {
    session: EntityId,
    spot: RenameSpot,
    field: Entity<TextEditor>,
    _listening: [Subscription; 2],
}

/// The name typed: trimmed and cut to the title's length; `None` when blank.
pub(super) fn typed_name(text: &str) -> Option<String> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return None;
    }
    Some(trimmed.chars().take(TASK_TITLE_LENGTH).collect())
}

impl AgentList {
    /// Turn the title of the session at `index` into a field holding its name, selected.
    pub fn start_rename(
        &mut self,
        (index, spot): (usize, RenameSpot),
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(tab) = self.agents.get(index) else {
            return;
        };
        let session = tab.view.entity_id();
        let current = tab.view.read(cx).snapshot.task_title().unwrap_or_default();
        let controls = self.controls.clone();
        let field = cx.new(|cx| {
            let mut field = TextEditor::prompt(&format!("agent-rename-{index}"), controls, cx);
            field.placeholder = crate::texts::sessions::session_name();
            let end = current.len();
            field.replace(0..0, &current, cx);
            field.anchor = 0;
            field.select(0..end, cx);
            field
        });
        let submit = cx.subscribe(&field, |list, _, action: &EditorAction, cx| {
            if matches!(action, EditorAction::Submit) {
                list.finish_rename(Leave::Keep, cx);
            }
        });
        let focus = field.read(cx).focus.clone();
        let blur = cx.on_blur(&focus, window, |list, _, cx| {
            list.finish_rename(Leave::Cancel, cx)
        });
        window.focus(&focus);
        self.renaming = Some(Renaming {
            session,
            spot,
            field,
            _listening: [submit, blur],
        });
        cx.notify();
    }

    /// The field, while the session at `index` is being renamed in `spot`.
    pub fn rename_field(&self, index: usize, spot: RenameSpot) -> Option<Entity<TextEditor>> {
        let renaming = self.renaming.as_ref()?;
        let tab = self.agents.get(index)?;
        (renaming.spot == spot && tab.view.entity_id() == renaming.session)
            .then(|| renaming.field.clone())
    }

    /// Leave the field: with `Leave::Keep` the typed name becomes the session's (blank takes it
    /// away), and the history records it.
    pub(super) fn finish_rename(&mut self, leave: Leave, cx: &mut Context<Self>) {
        let Some(renaming) = self.renaming.take() else {
            return;
        };
        cx.notify();
        if leave == Leave::Cancel {
            return;
        }
        let name = typed_name(renaming.field.read(cx).buffer().text());
        let Some(tab) = self
            .agents
            .iter()
            .find(|tab| tab.view.entity_id() == renaming.session)
        else {
            return;
        };
        tab.session
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
            .name(name.clone());
        let (provider, view) = (tab.provider, tab.view.clone());
        let id = view.update(cx, |view, cx| {
            view.snapshot.title = name;
            cx.notify();
            view.snapshot.session_id.clone()
        });
        if let Some(id) = id {
            self.rerecord(provider, &id);
            self.record_sessions(cx);
        }
    }

    /// Leave the field keeping the old name, as Escape does.
    pub fn cancel_rename(&mut self, cx: &mut Context<Self>) {
        self.finish_rename(Leave::Cancel, cx);
    }
}

/// The field drawn in place of a title, from anywhere the title is: Escape keeps the old name.
pub fn rename_element(list: &Entity<AgentList>, field: Entity<TextEditor>) -> AnyElement {
    let list = list.clone();
    div()
        .flex_1()
        .min_w_0()
        .text_size(theme::scaled(theme::TEXT_SIZE))
        // A press in the field stays there, rather than pressing the row or tab around it.
        .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .capture_key_down(move |event: &KeyDownEvent, _, cx| {
            if event.keystroke.key == "escape" {
                cx.stop_propagation();
                list.update(cx, AgentList::cancel_rename);
            }
        })
        .child(field)
        .into_any_element()
}
