// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 01:04:28.680178
//+ Revised: 	2026/11/18 13:03:56.791529
// -----------------------------------------------------------------------------

//! The user's own keyboard shortcuts: for each action they changed, the keys that run it now.
//! Actions they never changed keep the window's defaults, which live with the actions themselves.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// The most actions a file may change.
pub const MAX_KEYMAP_OVERRIDES: usize = 64;
/// The most keys one action may have.
pub const MAX_KEYS_PER_ACTION: usize = 4;
/// The longest action name or key text kept, in characters.
pub const MAX_KEY_TEXT: usize = 40;

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(default)]
pub struct Keymap {
    /// Action key ("show_all_agents") → its keys in GPUI's form ("ctrl-shift-a"); an empty list
    /// means the action has no key.
    pub overrides: BTreeMap<String, Vec<String>>,
}

impl Keymap {
    /// Whether every override is within the limits a file Orin wrote keeps.
    pub fn is_valid(&self) -> bool {
        let short = |text: &String| !text.is_empty() && text.chars().count() <= MAX_KEY_TEXT;
        self.overrides.len() <= MAX_KEYMAP_OVERRIDES
            && self.overrides.iter().all(|(action, keys)| {
                short(action) && keys.len() <= MAX_KEYS_PER_ACTION && keys.iter().all(short)
            })
    }

    /// The keys `action` runs with: the user's, or `defaults` when they never changed it.
    pub fn keys_for<'a>(&'a self, action: &str, defaults: &'a [String]) -> &'a [String] {
        self.overrides.get(action).map_or(defaults, Vec::as_slice)
    }

    /// Give `action` these keys, or put its defaults back when they are the defaults.
    pub fn set(&mut self, action: &str, keys: Vec<String>, defaults: &[String]) {
        if keys == defaults {
            self.overrides.remove(action);
        } else {
            self.overrides.insert(action.to_owned(), keys);
        }
    }
}
