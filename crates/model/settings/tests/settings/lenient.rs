/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/23 16:53:43.854224
+ Revised: 	2026/12/27 03:20:05.678944
*/

//! A choice from a newer Orin falls back on its own; damage is still refused.

use super::*;
use orin_i18n::Language;
use serde_json::{Value, json};

fn loaded(settings: Value) -> Result<WorkspaceSettings, SettingsError> {
    WorkspaceSettings::from_json(settings)
}

/// A file in which every choice has a name only a newer Orin knows.
fn newer_choices() -> Value {
    json!({
        "schema_version": 3,
        "editor_cursor": 9,
        "selected_provider": "opencode",
        "agent_options": {"opencode": {"model": "new"}, "claude": {"model": "opus"}},
        "viewer_mode": "blame",
        "appearance": {"theme": "solarized", "text_size": 15.0},
        "page": "onboarding",
        "language": "tlh",
        "layout": {
            "supervisor": {"terminal_dock": "floating", "review_tab": "history"},
            "mission": {"terminal_dock": "floating", "grid_review": {"review_tab": "history"}},
            "workbench": {
                "view": "search",
                "agents_as": "window",
                "terminal_dock": "floating",
                "groups": {"split": "grid", "second": {"viewer_mode": "blame"}},
            },
        },
    })
}

#[test]
fn regression_unknown_choices_fall_back_and_keep_everything_else() {
    // One unknown name used to make the whole file unreadable.
    let settings = loaded(newer_choices()).unwrap();
    assert_eq!(settings.editor_cursor, 9);
    assert_eq!(settings.viewer_mode, ViewerMode::default());
    assert_eq!(settings.appearance.theme, Theme::default());
    assert_eq!(settings.appearance.text_size, 15.0);
    assert_eq!(settings.page, None);
    assert_eq!(settings.language, None);
    let layout = &settings.layout;
    assert_eq!(layout.supervisor.terminal_dock, TerminalDock::default());
    assert_eq!(layout.supervisor.pane.review_tab, ReviewTab::default());
    assert_eq!(layout.mission.grid_review.review_tab, ReviewTab::default());
    assert_eq!(layout.workbench.view, SidebarView::default());
    assert_eq!(layout.workbench.agents_as, AgentsPlacement::default());
    assert_eq!(layout.workbench.groups.split, None);
}

#[test]
fn regression_an_unknown_agent_falls_back_and_its_options_are_kept() {
    // An agent only a newer Orin knows refused the whole file, layout and shortcuts included.
    let settings = loaded(newer_choices()).unwrap();
    let default = WorkspaceSettings::default().selected_provider;
    assert_eq!(settings.selected_provider, default);
    let directory = TempDir::new().unwrap();
    let store = SettingsStore::new(directory.path().join("workspace.json"));
    store.save(&settings).unwrap();
    let options = store.load().unwrap().agent_options;
    assert_eq!(options["opencode"]["model"], "new");
    assert_eq!(options["claude"]["model"], "opus");
}

#[test]
fn the_language_chosen_is_kept_and_none_is_left_out() {
    let untouched = serde_json::to_value(WorkspaceSettings::default()).unwrap();
    assert!(untouched.get("language").is_none(), "the system's is used");
    let chosen = loaded(json!({"schema_version": 3, "language": "gl"})).unwrap();
    assert_eq!(chosen.language, Some(Language::Galician));
    assert_eq!(serde_json::to_value(&chosen).unwrap()["language"], "gl");
}

#[test]
fn an_unknown_settings_section_opens_settings_on_its_first() {
    let settings = loaded(json!({"schema_version": 3, "page": {"settings": "plugins"}})).unwrap();
    assert_eq!(
        settings.page,
        Some(Page::Settings(SettingsSection::default()))
    );
    let settings = loaded(json!({"schema_version": 3, "page": {"plugin": "x"}})).unwrap();
    assert_eq!(settings.page, None);
}

#[test]
fn a_choice_of_the_wrong_kind_is_still_refused() {
    for damaged in [
        json!({"schema_version": 3, "appearance": {"theme": 4}}),
        json!({"schema_version": 3, "page": 4}),
        json!({"schema_version": 3, "selected_provider": 4}),
        json!({"schema_version": 3, "page": {"settings": 4}}),
        json!({"schema_version": 3, "layout": {"workbench": {"view": true}}}),
        json!({"schema_version": 3, "layout": {"workbench": {"groups": {"split": 1}}}}),
    ] {
        let refused = loaded(damaged.clone());
        assert!(matches!(refused, Err(SettingsError::Json(_))), "{damaged}");
    }
}

#[test]
fn regression_a_region_missing_a_field_takes_its_default() {
    let settings = loaded(json!({
        "schema_version": 3,
        "layout": {"supervisor": {"agents": {"visible": false}, "review": {"width": 400.0}}},
    }))
    .unwrap();
    let supervisor = &settings.layout.supervisor;
    assert!(!supervisor.agents.visible);
    assert_eq!(supervisor.agents.width, RegionId::Agents.limits().default);
    assert_eq!(supervisor.pane.review.width, 400.0);
    assert!(supervisor.pane.review.visible);
}
