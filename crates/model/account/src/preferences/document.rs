/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/30 03:59:34.120387
+ Revised: 	2026/12/02 16:35:23.304317
*/

//! The document itself: the synced fields read from the settings, laid over the last synced
//! document so what this Orin doesn't know survives. Applying one back is `apply.rs`'s.
//!
//! ```json
//! {"schema": 1, "theme": "dark", "text_size": 13.0, "layout": "workbench",
//!  "markdown_preview": false, "selected_provider": "claude",
//!  "agent_options": {"claude": {"model": "opus"}}, "check_updates": true,
//!  "keymaps": {"windows": {"show_all_agents": ["ctrl-shift-a"]}, "linux": {}, "macos": {}},
//!  "agent_chat": {"mentions_leave_out_ignored": true, "send_open_file": true,
//!   "send_selection": true, "context_from": "half",
//!   "hide_history_after": "fourteen_days", "after_restart": "continue",
//!   "send_key": "enter", "escape": "stops", "on_send": "to_end", "pin_prompt": "pin",
//!   "conversation_view": "full", "message_times": "shown", "before_send": "save_files"}}
//! ```

use super::fields::{AGENT_CHAT, AGENT_OPTIONS, KEYMAPS, SYNCED};
use orin_settings::WorkspaceSettings;
use serde_json::{Map, Value, json};

/// The document's shape this Orin writes and reads.
pub const SCHEMA: u64 = 1;
const SCHEMA_FIELD: &str = "schema";

/// Which system's shortcuts are this computer's: their keys differ between systems.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum System {
    Windows,
    Linux,
    Macos,
}

impl System {
    pub fn current() -> Self {
        if cfg!(windows) {
            Self::Windows
        } else if cfg!(target_os = "macos") {
            Self::Macos
        } else {
            Self::Linux
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Self::Windows => "windows",
            Self::Linux => "linux",
            Self::Macos => "macos",
        }
    }
}

/// The document's schema; a document without one is schema 1.
pub fn schema_of(document: &Value) -> u64 {
    document[SCHEMA_FIELD].as_u64().unwrap_or(SCHEMA)
}

/// The synced fields as `settings` has them, this computer's shortcuts under `system`.
pub fn from_settings(settings: &WorkspaceSettings, system: System) -> Value {
    let keymap: Map<String, Value> = settings
        .keymap
        .overrides
        .iter()
        .map(|(action, keys)| (action.clone(), json!(keys)))
        .collect();
    json!({
        SCHEMA_FIELD: SCHEMA,
        "theme": settings.appearance.theme,
        "text_size": settings.appearance.text_size,
        "layout": settings.layout.kind,
        "markdown_preview": settings.markdown_preview,
        "selected_provider": settings.selected_provider,
        AGENT_OPTIONS: settings.agent_options,
        "check_updates": settings.updates.check_automatically,
        KEYMAPS: {system.key(): keymap},
        AGENT_CHAT: settings.agent_chat,
    })
}

/// The document this computer would save: `base` (the last synced one, which keeps what this Orin
/// doesn't know, the other systems' shortcuts, values this Orin can't use and a layout still
/// waiting to switch) with the fields the user changed since `before`, the fields as they were
/// when last synced, over it. A field the base lacks is taken from this computer.
pub fn compose(base: Option<&Value>, now: &Value, before: &Value) -> Value {
    let mut document = base
        .filter(|base| base.is_object())
        .cloned()
        .unwrap_or_else(|| json!({}));
    let whole = |field: &&str| *field != KEYMAPS && *field != AGENT_CHAT;
    for field in SYNCED.iter().copied().filter(whole) {
        if document[field].is_null() || now[field] != before[field] {
            document[field] = now[field].clone();
        }
    }
    compose_choices(
        &mut document[AGENT_CHAT],
        &now[AGENT_CHAT],
        &before[AGENT_CHAT],
    );
    if !document[KEYMAPS].is_object() {
        document[KEYMAPS] = json!({});
    }
    if let Some(mine) = now[KEYMAPS].as_object() {
        for (system, keymap) in mine {
            if document[KEYMAPS][system].is_null() || before[KEYMAPS][system] != *keymap {
                document[KEYMAPS][system] = keymap.clone();
            }
        }
    }
    document[SCHEMA_FIELD] = json!(SCHEMA);
    document
}

/// Settings › Agents' choices in the document: each one this computer changed since `before`, or
/// the document lacks, from `now`; the rest, a newer Orin's choices included, as they were.
fn compose_choices(document: &mut Value, now: &Value, before: &Value) {
    if !document.is_object() {
        *document = json!({});
    }
    let Some(choices) = now.as_object() else {
        return;
    };
    for (choice, value) in choices {
        if document[choice].is_null() || before[choice] != *value {
            document[choice] = value.clone();
        }
    }
}
