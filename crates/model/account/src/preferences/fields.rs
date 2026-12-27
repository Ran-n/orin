/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/30 03:59:34.193772
+ Revised: 	2026/12/27 03:20:05.494538
*/

//! Which settings follow the account and which never leave this computer. Every setting is in
//! exactly one list: the test below fails for a new one until it is put in one.

/// The document's fields, each a setting (or part of one) every computer shares.
pub const SYNCED: [&str; 9] = [
    "theme",
    "text_size",
    "layout",
    "markdown_preview",
    "selected_provider",
    AGENT_OPTIONS,
    "check_updates",
    KEYMAPS,
    AGENT_CHAT,
];

pub const AGENT_OPTIONS: &str = "agent_options";
/// The changed shortcuts, per system: `keymaps.windows|linux|macos`.
pub const KEYMAPS: &str = "keymaps";
/// Settings › Agents' choices, merged and composed per choice so a newer Orin's survive.
pub const AGENT_CHAT: &str = "agent_chat";

/// Where each synced field lives in the settings file, as `section.field`.
pub const SYNCED_FROM: [&str; 9] = [
    "appearance.theme",
    "appearance.text_size",
    "layout.kind",
    "markdown_preview",
    "selected_provider",
    "agent_options",
    "updates.check_automatically",
    "keymap.overrides",
    "agent_chat",
];

/// What never leaves this computer, as `section` or `section.field` of the settings file: its
/// projects and paths, its window and regions, what it is doing, the skipped version, the fonts
/// (the installed families differ per computer) and the account's own bookkeeping.
pub const NEVER_SYNCED: [&str; 33] = [
    "schema_version",
    "project",
    "selected_file",
    "viewer_mode",
    "editor_cursor",
    "active_session",
    "layout.supervisor",
    "layout.workbench",
    "layout.mission",
    "layout.terminal_open",
    "layout.terminal_height",
    "appearance.interface_font",
    "appearance.code_font",
    "language",
    "page",
    "recent_projects",
    "open_projects",
    "tool_directories",
    "width",
    "height",
    "position",
    "position_scale",
    "maximized",
    "chat_window",
    "expanded_folders",
    "scroll_lines",
    "tree_row",
    "updates.last_check",
    "updates.skipped_version",
    "find",
    "keyboard_search",
    "account",
    "agent_launch",
];

#[cfg(test)]
mod tests {
    use super::{NEVER_SYNCED, SYNCED, SYNCED_FROM};
    use orin_settings::WorkspaceSettings;
    use serde_json::Value;
    use std::collections::BTreeSet;

    /// Every setting the file can hold, as `section.field` where a section is split between the
    /// lists, else as `section`.
    fn every_setting() -> BTreeSet<String> {
        let mut settings = WorkspaceSettings::default();
        // Fill what is left out of the file while empty, so it is listed too.
        settings.tool_directories.push("C:/tools".into());
        settings.keyboard_search = "x".into();
        settings.language = Some(Default::default());
        settings.open_projects.push(Default::default());
        settings.account.username = Some("x".into());
        settings.chat_window = Some(Default::default());
        settings
            .agent_launch
            .insert("claude".into(), Default::default());
        let Value::Object(file) = serde_json::to_value(&settings).unwrap() else {
            panic!("the settings are an object");
        };
        let split: BTreeSet<&str> = SYNCED_FROM
            .iter()
            .chain(NEVER_SYNCED.iter())
            .filter_map(|path| path.split_once('.').map(|(section, _)| section))
            .collect();
        file.iter()
            .flat_map(|(name, value)| match value {
                Value::Object(fields) if split.contains(name.as_str()) => fields
                    .keys()
                    .map(|field| format!("{name}.{field}"))
                    .collect::<Vec<_>>(),
                _ => vec![name.clone()],
            })
            .collect()
    }

    #[test]
    fn unit_every_setting_is_synced_or_never_synced_and_not_both() {
        let listed: Vec<&str> = SYNCED_FROM
            .iter()
            .chain(NEVER_SYNCED.iter())
            .copied()
            .collect();
        let unique: BTreeSet<&str> = listed.iter().copied().collect();
        assert_eq!(
            unique.len(),
            listed.len(),
            "a setting is in both lists, or twice"
        );
        let every = every_setting();
        let unlisted: Vec<&String> = every
            .iter()
            .filter(|name| !unique.contains(name.as_str()))
            .collect();
        assert!(
            unlisted.is_empty(),
            "put each new setting in SYNCED_FROM or NEVER_SYNCED: {unlisted:?}"
        );
        let gone: Vec<&&str> = unique
            .iter()
            .filter(|name| !every.contains(**name))
            .collect();
        assert!(gone.is_empty(), "listed but not a setting: {gone:?}");
        assert_eq!(SYNCED.len(), SYNCED_FROM.len());
    }
}
