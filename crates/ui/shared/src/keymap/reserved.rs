// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/23 17:15:49.573812
//+ Revised: 	2026/11/23 17:15:49.573812
// -----------------------------------------------------------------------------

//! The keys that edit text in every editor, field and prompt, which no action may take: bound to
//! one, the key would stop working wherever text is typed.

use gpui::Keystroke;

/// Every editing key, in GPUI's form. Ctrl stands for Cmd too, as the editors read it.
pub const EDITING_KEYS: &[&str] = &[
    "ctrl-a",
    "ctrl-c",
    "ctrl-x",
    "ctrl-v",
    "ctrl-z",
    "ctrl-shift-z",
    "ctrl-y",
    "ctrl-s",
    "ctrl-f",
    "ctrl-h",
    "ctrl-g",
    "ctrl-l",
    "ctrl-/",
    "ctrl-shift-k",
    "ctrl-left",
    "ctrl-right",
    "ctrl-home",
    "ctrl-end",
    "ctrl-shift-left",
    "ctrl-shift-right",
    "ctrl-shift-home",
    "ctrl-shift-end",
    "ctrl-backspace",
    "ctrl-delete",
    "alt-up",
    "alt-down",
    "alt-shift-up",
    "alt-shift-down",
];

/// Whether `key` (in GPUI's form) edits text.
pub fn is_editing_key(key: &str) -> bool {
    let Some(pressed) = as_editors_read(key) else {
        return false;
    };
    EDITING_KEYS
        .iter()
        .any(|reserved| as_editors_read(reserved).as_ref() == Some(&pressed))
}

/// `key` with Cmd read as Ctrl; `None` for text that is no key.
fn as_editors_read(key: &str) -> Option<String> {
    let mut keystroke = Keystroke::parse(key).ok()?;
    if std::mem::take(&mut keystroke.modifiers.platform) {
        keystroke.modifiers.control = true;
    }
    Some(keystroke.unparse())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::keymap::SHORTCUTS;

    #[test]
    fn unit_no_default_shortcut_takes_an_editing_key() {
        for entry in SHORTCUTS {
            for key in entry.defaults() {
                assert!(!is_editing_key(&key), "{} is {key}", entry.name);
            }
        }
    }

    #[test]
    fn unit_editing_keys_are_recognised_however_they_are_written() {
        for key in EDITING_KEYS {
            assert!(is_editing_key(key), "{key}");
        }
        assert!(is_editing_key("cmd-c") && is_editing_key("shift-ctrl-z"));
        assert!(is_editing_key("shift-alt-up"));
        for free in [
            "ctrl-shift-a",
            "ctrl-n",
            "ctrl-alt-c",
            "f5",
            "alt-c",
            "no key",
        ] {
            assert!(!is_editing_key(free), "{free}");
        }
    }
}
