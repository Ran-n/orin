// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 01:04:22.059810
//+ Revised: 	2026/11/26 15:30:45.575609
// -----------------------------------------------------------------------------

//! The keys in force: the defaults with the user's changes over them, bound in GPUI and kept in a
//! global for the tooltips and menus that quote them.

use super::{
    actions::{SHORTCUTS, Shortcut, shortcut},
    reserved::is_editing_key,
};
use crate::actions::{CloseMenu, CloseSettings};
use gpui::{App, Global, KeyBinding, Keystroke};
use orin_settings::Keymap;
use std::collections::BTreeMap;

/// Each action's keys, by its stored name.
pub type Resolved = BTreeMap<&'static str, Vec<String>>;

struct CurrentKeys(Resolved);

impl Global for CurrentKeys {}

/// `text` in GPUI's form ("ctrl-shift-a") when it is one keystroke GPUI can bind, else `None`.
pub fn normalized(text: &str) -> Option<String> {
    if text.trim().is_empty() || text.contains(char::is_whitespace) {
        return None;
    }
    Keystroke::parse(text)
        .ok()
        .map(|keystroke| keystroke.unparse())
}

/// Every action's keys: its defaults, or the user's where they changed it. An action or key
/// Orin doesn't know is left out with a warning, and the rest still apply.
pub fn resolve(keymap: &Keymap) -> Resolved {
    for action in keymap
        .overrides
        .keys()
        .filter(|key| shortcut(key).is_none())
    {
        tracing::warn!(target: "orin::keymap", action, "Unknown action in the saved shortcuts");
    }
    SHORTCUTS
        .iter()
        .map(|entry| (entry.key, bindable_keys(entry, keymap)))
        .collect()
}

/// The keys `entry` runs with under `keymap`, leaving out (with a warning) any that don't parse, and
/// any key that edits text unless it is one of the action's own defaults: Settings › Keyboard
/// refuses those, and one written into the file would take it from every editor.
fn bindable_keys(entry: &Shortcut, keymap: &Keymap) -> Vec<String> {
    let defaults = entry.defaults();
    let keys = keymap.keys_for(entry.key, &defaults);
    keys.iter()
        .filter_map(|text| {
            let key = normalized(text);
            if key.is_none() {
                tracing::warn!(target: "orin::keymap", action = entry.key, key = %text,
                    "Saved shortcut is not a key Orin can bind");
            }
            key
        })
        .filter(|key| {
            let taken = is_editing_key(key) && !defaults.contains(key);
            if taken {
                tracing::warn!(target: "orin::keymap", action = entry.key, key = %key,
                    "Saved shortcut edits text, so it is left to the editors");
            }
            !taken
        })
        .collect()
}

/// Bind every action to its keys from `keymap`, replacing whatever was bound before.
pub fn apply(keymap: &Keymap, cx: &mut App) {
    let resolved = resolve(keymap);
    cx.clear_key_bindings();
    cx.bind_keys([
        KeyBinding::new("escape", CloseSettings, Some("Settings")),
        KeyBinding::new("escape", CloseMenu, Some("Menu")),
    ]);
    let bindings = SHORTCUTS
        .iter()
        .flat_map(|entry| resolved[entry.key].iter().map(|key| (entry.bind)(key)))
        .collect::<Vec<_>>();
    cx.bind_keys(bindings);
    tracing::debug!(target: "orin::keymap", changed = keymap.overrides.len(), "Shortcuts bound");
    cx.set_global(CurrentKeys(resolved));
}

/// Every action's keys now: the bound ones, or the defaults before anything is bound.
pub fn current(cx: &App) -> Resolved {
    match cx.try_global::<CurrentKeys>() {
        Some(current) => current.0.clone(),
        None => resolve(&Keymap::default()),
    }
}

/// The keys `action` runs with now: the bound ones, or its defaults before anything is bound.
pub fn keys(action: &str, cx: &App) -> Vec<String> {
    match cx.try_global::<CurrentKeys>() {
        Some(current) => current.0.get(action).cloned().unwrap_or_default(),
        None => shortcut(action).map(Shortcut::defaults).unwrap_or_default(),
    }
}

/// The other actions that `key` already runs, in `resolved`.
pub fn clashes(resolved: &Resolved, action: &str, key: &str) -> Vec<&'static Shortcut> {
    let runs = |entry: &&Shortcut| {
        resolved
            .get(entry.key)
            .is_some_and(|keys| keys.iter().any(|bound| bound == key))
    };
    SHORTCUTS
        .iter()
        .filter(|entry| entry.key != action)
        .filter(runs)
        .collect()
}
