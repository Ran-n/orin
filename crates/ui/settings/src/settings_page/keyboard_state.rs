/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/18 01:04:22.411196
+ Revised: 	2026/12/27 04:09:35.566745
*/

//! What Settings › Keyboard is in the middle of: the search, the row recording a key, a key
//! refused or already taken, and Reset all waiting for its answer. Recording takes every key
//! press before the window's shortcuts see it, so the key being recorded never runs its action.

use super::SettingsPage;
use crate::{
    controls::Controls, editor::TextEditor, keymap, shared::SharedAccess, texts::keyboard as texts,
};
use gpui::{AppContext, Context, Entity, Keystroke, Subscription};

/// Keys that only change what the next key means.
const MODIFIER_KEYS: [&str; 6] = [
    "shift", "control", "alt", "platform", "function", "capslock",
];

/// Keys another action already runs, recorded for `action` or its defaults being put back,
/// waiting for Use here or Cancel.
pub struct Clash {
    pub action: &'static str,
    /// What the action gets.
    pub keys: Vec<String>,
    /// The first of them that is taken, as the question names it.
    pub key: String,
    pub others: Vec<&'static str>,
}

/// Why a recorded key was not taken.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// It would type into a text field instead of running an action.
    Types,
    /// It edits text (copy, undo), which would stop working everywhere text is typed.
    Edits,
}

impl Refusal {
    pub fn reason(self) -> &'static str {
        match self {
            Self::Types => texts::key_types(),
            Self::Edits => texts::key_edits(),
        }
    }
}

pub struct KeyboardState {
    pub search: Entity<TextEditor>,
    pub recording: Option<&'static str>,
    pub refused: Option<Refusal>,
    pub clash: Option<Clash>,
    pub confirm_reset_all: bool,
    /// Holds the key interceptor while a row records; dropping it gives the keys back.
    pub(super) interceptor: Option<Subscription>,
}

/// What a key press means to the row recording.
#[derive(Debug, PartialEq, Eq)]
pub enum Pressed {
    Cancel,
    /// Backspace or Delete: the action keeps no key.
    Clear,
    /// A modifier on its own: wait for the key it goes with.
    Wait,
    Refused(Refusal),
    Key(String),
}

/// The meaning of `keystroke` to a recording row: a key needs Ctrl, Alt or Cmd, or is a function
/// key, so it never types into the composer.
pub fn pressed(keystroke: &Keystroke) -> Pressed {
    let held = keystroke.modifiers;
    let commands = held.control || held.alt || held.platform || held.function;
    let key = keystroke.key.as_str();
    let function_key = key.len() > 1 && key.starts_with('f') && key[1..].parse::<u8>().is_ok();
    match key {
        "escape" if !commands && !held.shift => Pressed::Cancel,
        "backspace" | "delete" if !commands && !held.shift => Pressed::Clear,
        _ if MODIFIER_KEYS.contains(&key) || key.is_empty() => Pressed::Wait,
        _ if commands || function_key => {
            let refused = Pressed::Refused(Refusal::Types);
            match keymap::normalized(&keystroke.unparse()) {
                Some(key) if keymap::is_editing_key(&key) => Pressed::Refused(Refusal::Edits),
                key => key.map_or(refused, Pressed::Key),
            }
        }
        _ => Pressed::Refused(Refusal::Types),
    }
}

impl KeyboardState {
    /// The section's state, its search box holding `search` (remembered from the last run).
    pub fn new(controls: Controls, search: &str, cx: &mut Context<SettingsPage>) -> Self {
        let search = search_field(controls, search, cx);
        observe_search(&search, cx);
        Self {
            search,
            recording: None,
            refused: None,
            clash: None,
            confirm_reset_all: false,
            interceptor: None,
        }
    }

    /// Have the empty search field say what it is for in the language in use, before each drawing: it
    /// may have changed since the last one.
    pub(super) fn name_search(&self, cx: &mut Context<SettingsPage>) {
        self.search
            .update(cx, |field, _| field.placeholder = texts::search());
    }

    /// Stop recording, forget a pending clash and question, and give the keys back.
    pub fn settle(&mut self) {
        self.recording = None;
        self.refused = None;
        self.clash = None;
        self.confirm_reset_all = false;
        self.interceptor = None;
    }
}

/// The search box, holding `search` as the last run left it.
fn search_field(
    controls: Controls,
    search: &str,
    cx: &mut Context<SettingsPage>,
) -> Entity<TextEditor> {
    cx.new(|cx| {
        let mut field = TextEditor::prompt("keyboard-search", controls, cx);
        field.replace(0..0, search, cx);
        field
    })
}

/// Keeps the search text in the settings as it is typed, so it is remembered between runs.
fn observe_search(search: &Entity<TextEditor>, cx: &mut Context<SettingsPage>) {
    cx.observe(search, |page, field, cx| {
        let text = field.read(cx).buffer().text().to_owned();
        page.change_settings(cx, |settings| settings.keyboard_search = text);
        cx.notify();
    })
    .detach();
}
