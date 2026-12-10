/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/30 03:59:34.964641
+ Revised: 	2026/12/10 00:18:33.379694
*/

//! The document and the merge: what is read from the settings and nothing else, what a newer
//! Orin's fields and values come to, and the merge's rules, with properties over random changes.

use super::{SCHEMA, System, apply, compose, from_settings, merge};
use orin_settings::{LayoutKind, Theme, WorkspaceSettings};
use proptest::prelude::*;
use serde_json::{Value, json};

/// Absolute on every system, as the settings' check wants: a `D:/` path isn't on Linux or macOS.
fn private_project() -> std::path::PathBuf {
    std::env::temp_dir().join("private").join("project")
}

fn settings() -> WorkspaceSettings {
    WorkspaceSettings {
        project: Some(private_project()),
        tool_directories: vec![std::env::temp_dir().join("secret").join("tools")],
        ..WorkspaceSettings::default()
    }
}

#[test]
fn unit_the_document_holds_the_synced_fields_and_no_path() {
    let document = from_settings(&settings(), System::Windows);
    let text = document.to_string();
    assert!(
        !text.contains("private") && !text.contains("secret"),
        "{text}"
    );
    assert_eq!(document["schema"], json!(SCHEMA));
    assert_eq!(document["theme"], json!("gruvbox_dark"));
    assert_eq!(document["layout"], json!("supervisor"));
    assert!(document["keymaps"]["windows"].is_object());
    assert!(document["keymaps"].get("linux").is_none());
}

#[test]
fn unit_a_document_applied_changes_the_synced_settings_only() {
    let mut settings = settings();
    let document = json!({"schema": 1, "theme": "light", "layout": "workbench", "text_size": 15.0,
        "keymaps": {"windows": {"show_all_agents": ["ctrl-shift-y"]}, "linux": {"x": ["ctrl-x"]}}});
    let applied = apply(&document, &mut settings, System::Windows);
    assert_eq!(applied.changed, ["theme", "text_size", "layout", "keymaps"]);
    assert!(applied.refused.is_empty());
    assert_eq!(settings.appearance.theme, Theme::Light);
    assert_eq!(settings.layout.kind, LayoutKind::Workbench);
    assert_eq!(
        settings.keymap.overrides["show_all_agents"],
        ["ctrl-shift-y"]
    );
    assert!(
        !settings.keymap.overrides.contains_key("x"),
        "another system's shortcuts stay apart"
    );
    assert_eq!(
        settings.project.as_deref(),
        Some(private_project().as_path())
    );
}

#[test]
fn unit_a_value_out_of_limits_or_unknown_is_refused_and_the_rest_applies() {
    let mut settings = settings();
    let document = json!({"theme": "neon", "text_size": 99.0, "selected_provider": "future_agent",
        "markdown_preview": true, "layout": "workbench"});
    let applied = apply(&document, &mut settings, System::Windows);
    assert_eq!(applied.refused, ["theme", "text_size", "selected_provider"]);
    assert_eq!(applied.changed, ["layout", "markdown_preview"]);
    assert!(settings.validate().is_ok());
}

#[test]
fn unit_a_newer_orins_field_and_other_systems_shortcuts_survive_a_save() {
    let base = json!({"schema": 1, "theme": "dark", "future": {"kept": true},
        "keymaps": {"macos": {"a": ["cmd-a"]}}});
    let now = from_settings(&settings(), System::Windows);
    let document = compose(Some(&base), &now, &now);
    assert_eq!(document["future"], json!({"kept": true}));
    assert_eq!(document["keymaps"]["macos"], json!({"a": ["cmd-a"]}));
    assert!(document["keymaps"]["windows"].is_object());
}

#[test]
fn unit_a_value_this_orin_cant_use_is_kept_until_the_user_changes_it() {
    let base = json!({"schema": 1, "theme": "neon"});
    let before = from_settings(&settings(), System::Windows);
    let kept = compose(Some(&base), &before, &before);
    assert_eq!(kept["theme"], json!("neon"));
    let mut changed = settings();
    changed.appearance.theme = Theme::Light;
    let now = from_settings(&changed, System::Windows);
    assert_eq!(compose(Some(&base), &now, &before)["theme"], json!("light"));
}

#[test]
fn unit_the_merge_keeps_each_sides_change_and_this_computers_on_a_clash() {
    let base = json!({"theme": "dark", "layout": "supervisor", "text_size": 13.0});
    let local = json!({"theme": "light", "layout": "supervisor", "text_size": 14.0});
    let remote = json!({"theme": "gruvbox_light", "layout": "workbench", "text_size": 13.0});
    let merged = merge(&base, &local, &remote);
    assert_eq!(
        merged,
        json!({"theme": "light", "layout": "workbench", "text_size": 14.0})
    );
}

#[test]
fn unit_shortcuts_changed_on_two_computers_are_both_kept_and_a_removal_holds() {
    let base = json!({"keymaps": {"windows": {"a": ["ctrl-a"], "b": ["ctrl-b"]}}});
    let local = json!({"keymaps": {"windows": {"a": ["ctrl-1"], "b": ["ctrl-b"]}}});
    let remote = json!({"keymaps": {"windows": {"a": ["ctrl-a"], "c": ["ctrl-c"]}}});
    let merged = merge(&base, &local, &remote);
    assert_eq!(
        merged,
        json!({"keymaps": {"windows": {"a": ["ctrl-1"], "c": ["ctrl-c"]}}})
    );
}

#[test]
fn unit_a_field_merges_right_in_all_nine_cases() {
    // Each side left the field alone, changed it, or removed it; when both did something, this
    // computer's wins.
    let side =
        |value: Option<&str>| value.map_or_else(|| json!({}), |value| json!({"theme": value}));
    let cases = [
        (Some("dark"), Some("dark"), Some("dark")),
        (Some("dark"), Some("light"), Some("light")),
        (Some("dark"), None, None),
        (Some("light"), Some("dark"), Some("light")),
        (Some("light"), Some("gruvbox_light"), Some("light")),
        (Some("light"), None, Some("light")),
        (None, Some("dark"), None),
        (None, Some("light"), None),
        (None, None, None),
    ];
    for (local, remote, merged) in cases {
        let base = side(Some("dark"));
        assert_eq!(
            merge(&base, &side(local), &side(remote)),
            side(merged),
            "local {local:?}, remote {remote:?}"
        );
    }
}

fn theme() -> impl Strategy<Value = Value> {
    prop::sample::select(vec!["dark", "light", "gruvbox_dark", "gruvbox_light"])
        .prop_map(|t| json!(t))
}

fn document() -> impl Strategy<Value = Value> {
    (
        theme(),
        10u32..=20,
        any::<bool>(),
        prop::option::of("[a-c]"),
    )
        .prop_map(|(theme, size, preview, key)| {
            let keymap = key.map_or(json!({}), |key| json!({key: ["ctrl-k"]}));
            json!({"theme": theme, "text_size": f64::from(size), "markdown_preview": preview,
                "keymaps": {"windows": keymap}})
        })
}

proptest! {
    #[test]
    fn property_a_side_left_alone_takes_the_other(base in document(), changed in document()) {
        prop_assert_eq!(merge(&base, &base, &changed), changed.clone());
        prop_assert_eq!(merge(&base, &changed, &base), changed);
    }

    #[test]
    fn property_the_merge_is_settled_once_both_agree(base in document(), local in document(), remote in document()) {
        let merged = merge(&base, &local, &remote);
        prop_assert_eq!(merge(&base, &merged, &merged), merged.clone());
        // Merging again against the merged document changes nothing.
        prop_assert_eq!(merge(&merged, &merged, &merged), merged);
    }

    #[test]
    fn property_a_merged_document_always_applies(base in document(), local in document(), remote in document()) {
        let mut settings = WorkspaceSettings::default();
        let applied = apply(&merge(&base, &local, &remote), &mut settings, System::Windows);
        prop_assert!(applied.refused.is_empty());
        prop_assert!(settings.validate().is_ok());
    }
}
