// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 01:04:22.127207
//+ Revised: 	2026/11/18 20:22:36.486763
// -----------------------------------------------------------------------------

//! How a key is shown: "Ctrl+Shift+A" on Windows and Linux, "⇧⌘A" on macOS.

use super::bind::keys;
use gpui::{App, Keystroke, Modifiers};

/// How a platform writes a key: macOS with modifier symbols, the others with modifier words.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyStyle {
    /// "⇧⌘A".
    Mac,
    /// "Ctrl+Shift+A", on Windows and Linux.
    Words,
}

impl KeyStyle {
    /// The style of the platform Orin runs on.
    pub fn current() -> Self {
        if cfg!(target_os = "macos") {
            Self::Mac
        } else {
            Self::Words
        }
    }
}

/// `key` (GPUI's form) as this platform shows it.
pub fn label(key: &str) -> String {
    label_for(key, KeyStyle::current())
}

/// `key` as written in `style`; the text itself when it doesn't parse.
pub fn label_for(key: &str, style: KeyStyle) -> String {
    let Ok(keystroke) = Keystroke::parse(key) else {
        return key.to_owned();
    };
    let name = key_name(&keystroke.key);
    match style {
        KeyStyle::Mac => mac_label(keystroke.modifiers, &name),
        KeyStyle::Words => windows_label(keystroke.modifiers, &name),
    }
}

/// Modifier symbols in macOS order, then `name`: "⇧⌘A".
fn mac_label(held: Modifiers, name: &str) -> String {
    let marks = [
        (held.control, "⌃"),
        (held.alt, "⌥"),
        (held.shift, "⇧"),
        (held.platform, "⌘"),
    ];
    let fn_key = [(held.function, "fn ")];
    held_parts(&marks).concat() + held_parts(&fn_key).concat().as_str() + name
}

/// Modifier words joined with "+", then `name`: "Ctrl+Shift+A".
fn windows_label(held: Modifiers, name: &str) -> String {
    let words = [
        (held.control, "Ctrl"),
        (held.alt, "Alt"),
        (held.shift, "Shift"),
        (held.platform, "Win"),
        (held.function, "Fn"),
    ];
    let mut parts = held_parts(&words);
    parts.push(name);
    parts.join("+")
}

/// The names of the modifiers that are held, in order.
fn held_parts<'a>(modifiers: &[(bool, &'a str)]) -> Vec<&'a str> {
    modifiers
        .iter()
        .filter(|(held, _)| *held)
        .map(|(_, name)| *name)
        .collect()
}

/// A key's own name: one letter capitalised, a named key in title case ("Enter", "F5").
fn key_name(key: &str) -> String {
    match key {
        "escape" => "Esc".into(),
        "pageup" => "Page Up".into(),
        "pagedown" => "Page Down".into(),
        _ => {
            let mut chars = key.chars();
            chars.next().map_or_else(String::new, |first| {
                first.to_uppercase().chain(chars).collect()
            })
        }
    }
}

/// The first key `action` runs with now, as shown, or `None` when it has no key.
pub fn shortcut_text(action: &str, cx: &App) -> Option<String> {
    keys(action, cx).first().map(|key| label(key))
}

/// `text` with the action's current key after it in brackets ("Start an agent (Ctrl+N)"), or
/// `text` alone when the action has no key.
pub fn with_keys(text: &str, action: &str, cx: &App) -> String {
    match shortcut_text(action, cx) {
        Some(key) => format!("{text} ({key})"),
        None => text.to_owned(),
    }
}
