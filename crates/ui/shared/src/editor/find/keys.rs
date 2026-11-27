// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 22:27:52.011761
//+ Revised: 	2026/11/25 19:51:06.897016
// -----------------------------------------------------------------------------

//! The keys that open the bar from a file, the ones the whole bar answers (those, F3 / Shift+F3,
//! Ctrl+S and Esc), and Enter / Shift+Enter in its fields. Replace and Replace all are here too.

use super::FindMode;
use crate::editor::{EditorAction, Step, TextEditor};
use gpui::{Context, KeyDownEvent, Modifiers, Window};
use orin_editor::{TextEdit, replace_all};

impl TextEditor {
    /// Ctrl+F, Ctrl+H, Ctrl+G and F3 in a file. Returns whether the key was one of them.
    pub fn find_key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if self.document().is_none() {
            return false;
        }
        if let Some(mode) = opening_mode(event.keystroke.key.as_str(), event.keystroke.modifiers) {
            self.open_find(mode, window, cx);
            return true;
        }
        self.find_shortcut(event, window, cx)
    }

    /// F3 and Esc while the bar is open: the next or previous match, or close the bar.
    fn find_shortcut(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        match event.keystroke.key.as_str() {
            "f3" if self.find.is_some() => self.step_match(step_for(event), cx),
            "escape" if self.find.is_some() => self.close_find(window, cx),
            _ => return false,
        }
        true
    }

    /// Keys in the bar, seen before its fields and buttons get them.
    pub(super) fn bar_key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.bar_shortcut(event, window, cx) || self.field_enter(event, window, cx) {
            cx.stop_propagation();
        }
    }

    /// The keys that do the same wherever the keyboard is in the bar. Returns whether the key was
    /// one of them.
    fn bar_shortcut(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let (key, modifiers) = (event.keystroke.key.as_str(), event.keystroke.modifiers);
        if let Some(mode) = opening_mode(key, modifiers) {
            self.open_find(mode, window, cx);
            return true;
        }
        match key {
            "escape" => self.close_find(window, cx),
            "s" if is_command(modifiers) => cx.emit(EditorAction::Save),
            "f3" if self.finds_text() => self.step_match(step_for(event), cx),
            _ => return false,
        }
        true
    }

    /// Enter in one of the bar's fields; a button's Enter is its own. Returns whether it was.
    fn field_enter(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if event.keystroke.key != "enter" || !self.types_in_bar(window, cx) {
            return false;
        }
        if self.finds_text() {
            self.step_match(step_for(event), cx);
        } else {
            self.go_to_line(window, cx);
        }
        true
    }

    /// Whether the keyboard is in one of the bar's fields.
    fn types_in_bar(&self, window: &Window, cx: &Context<Self>) -> bool {
        self.find.as_ref().is_some_and(|state| {
            [&state.query, &state.replacement]
                .iter()
                .any(|field| field.read(cx).focus.is_focused(window))
        })
    }

    /// Replace the current match and move to the next.
    pub fn replace_current(&mut self, cx: &mut Context<Self>) {
        self.renew_matches(cx);
        let Some((found, replacement)) = self.current_and_replacement(cx) else {
            return;
        };
        let end = found.start + replacement.len();
        self.apply(&TextEdit::new(found, replacement, end..end), cx);
        self.refresh_matches(cx);
        self.select_current(cx);
    }

    /// Replace every match as one undo step.
    pub fn replace_every(&mut self, cx: &mut Context<Self>) {
        self.renew_matches(cx);
        let Some(state) = self.find.as_ref() else {
            return;
        };
        let replacement = state.replacement.read(cx).buffer().text().to_owned();
        if let Some(edit) = replace_all(self.buffer().text(), &state.matches, &replacement) {
            self.apply(&edit, cx);
        }
        self.refresh_matches(cx);
    }

    fn current_and_replacement(
        &self,
        cx: &Context<Self>,
    ) -> Option<(std::ops::Range<usize>, String)> {
        let state = self.find.as_ref()?;
        let found = state.matches.get(state.current?)?.clone();
        Some((found, state.replacement.read(cx).buffer().text().to_owned()))
    }
}

/// The mode Ctrl+F, Ctrl+H or Ctrl+G opens the bar in, for a key that names one.
fn opening_mode(key: &str, modifiers: Modifiers) -> Option<FindMode> {
    let command = is_command(modifiers);
    match key {
        "f" if command && !modifiers.shift => Some(FindMode::Find { replace: false }),
        "h" if command && !modifiers.shift => Some(FindMode::Find { replace: true }),
        "g" if command && !modifiers.shift => Some(FindMode::GoToLine),
        _ => None,
    }
}

/// Ctrl, or Cmd on macOS. Ctrl+Alt is AltGr, which types a character on many layouts.
fn is_command(modifiers: Modifiers) -> bool {
    (modifiers.control || modifiers.platform) && !modifiers.alt
}

/// Enter and F3 step to the next match; with Shift, to the previous one.
fn step_for(event: &KeyDownEvent) -> Step {
    if event.keystroke.modifiers.shift {
        Step::Previous
    } else {
        Step::Next
    }
}
