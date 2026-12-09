// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 12:25:51.086012
//+ Revised: 	2026/11/29 18:09:38.403087
// -----------------------------------------------------------------------------

//! What each setting offers, its defaults, and how choices are remembered.

use super::*;

#[test]
fn contract_viewer_modes_have_stable_identifiers() {
    for (mode, key, label) in [
        (ViewerMode::File, "file", "File"),
        (ViewerMode::Unstaged, "unstaged", "Unstaged"),
        (ViewerMode::Staged, "staged", "Staged"),
    ] {
        assert_eq!(mode.key(), key);
        assert_eq!(mode.label(), label);
        assert_eq!(serde_json::to_value(mode).unwrap(), key);
    }
}

#[test]
fn contract_regions_have_stable_identifiers() {
    for (region, key, title) in [
        (RegionId::Agents, "agents", "Agents"),
        (RegionId::Conversation, "conversation", "Conversation"),
        (RegionId::Review, "review", "Review"),
        (RegionId::Documents, "documents", "Documents"),
        (RegionId::Terminal, "terminal", "Terminal"),
    ] {
        assert_eq!(region.key(), key);
        assert_eq!(region.title(), title);
        assert_eq!(serde_json::to_value(region).unwrap(), key);
    }
}

#[test]
fn contract_terminal_docks_have_stable_identifiers() {
    for (dock, key) in [
        (TerminalDock::Bottom, "bottom"),
        (TerminalDock::Column, "column"),
    ] {
        assert_eq!(dock.key(), key);
        assert_eq!(serde_json::to_value(dock).unwrap(), key);
    }
}

#[test]
fn contract_review_tabs_have_stable_identifiers() {
    for (tab, key) in [(ReviewTab::Changes, "changes"), (ReviewTab::Files, "files")] {
        assert_eq!(tab.key(), key);
        assert_eq!(serde_json::to_value(tab).unwrap(), key);
    }
}

#[test]
fn contract_themes_say_whether_they_are_dark() {
    for (theme, dark) in [
        (Theme::GruvboxDark, true),
        (Theme::Dark, true),
        (Theme::GruvboxLight, false),
        (Theme::Light, false),
    ] {
        assert_eq!(theme.is_dark(), dark);
    }
}

#[test]
fn updates_default_on_and_round_trip() {
    let defaults = WorkspaceSettings::default().updates;
    assert!(
        defaults.check_automatically,
        "update checks are on by default"
    );
    assert_eq!(defaults.last_check, None);
    assert_eq!(defaults.skipped(), None);
    // A file from before Settings › Updates existed loads with the defaults.
    let mut value: serde_json::Value =
        serde_json::from_str(&golden(include_str!("../golden/workspace-v3.json"))).unwrap();
    value.as_object_mut().unwrap().remove("updates");
    let older = WorkspaceSettings::from_json(value).unwrap();
    assert_eq!(older.updates, Updates::default());
    assert_eq!(older.selected_file, fixed_settings().selected_file);
    // Choices survive a save and a load.
    let directory = TempDir::new().unwrap();
    let store = SettingsStore::new(directory.path().join("workspace.json"));
    let settings = fixed_settings();
    store.save(&settings).unwrap();
    let loaded = store.load().unwrap();
    assert_eq!(loaded.updates, settings.updates);
    assert_eq!(
        loaded.updates.skipped(),
        Some(semver::Version::new(0, 3, 0))
    );
}

#[test]
fn moving_a_region_reorders_without_losing_any() {
    let mut settings = WorkspaceSettings::default();
    let supervisor = &mut settings.layout.supervisor;
    supervisor.move_region(RegionId::Review, 0);
    assert_eq!(
        supervisor.order,
        [
            RegionId::Review,
            RegionId::Agents,
            RegionId::Conversation,
            RegionId::Documents,
            RegionId::Terminal
        ]
    );
    supervisor.move_region(RegionId::Agents, 99);
    assert_eq!(supervisor.order.last(), Some(&RegionId::Agents));
    supervisor.move_region(RegionId::Agents, 1);
    assert_eq!(supervisor.order[1], RegionId::Agents);
    assert!(supervisor.order_is_complete());
    settings.validate().unwrap();
}

#[test]
fn text_size_steps_stay_within_range_and_invalid_sizes_are_rejected() {
    let mut appearance = Appearance::default();
    for _ in 0..20 {
        appearance.step_text_size(1.0);
    }
    assert_eq!(appearance.text_size, Appearance::MAX_TEXT_SIZE);
    for _ in 0..20 {
        appearance.step_text_size(-1.0);
    }
    assert_eq!(appearance.text_size, Appearance::MIN_TEXT_SIZE);
    assert_eq!(Appearance::default().scale(), 1.0);
    for size in [9.0, 21.0, f32::NAN, f32::INFINITY] {
        let mut settings = WorkspaceSettings::default();
        settings.appearance.text_size = size;
        assert!(
            matches!(
                settings.validate(),
                Err(SettingsError::Invalid("text size"))
            ),
            "{size}"
        );
    }
}

#[test]
fn gruvbox_dark_is_the_default_and_every_theme_has_a_stable_key() {
    assert_eq!(
        WorkspaceSettings::default().appearance.theme,
        Theme::GruvboxDark
    );
    assert_eq!(Theme::GruvboxDark.label(), "Gruvbox Dark Hard");
    for theme in Theme::ALL {
        let key = serde_json::to_value(theme).unwrap();
        assert_eq!(key, serde_json::json!(theme.key()));
        assert_eq!(serde_json::from_value::<Theme>(key).unwrap(), theme);
        assert!(!theme.label().is_empty());
    }
    // Files saved before the theme chooser keep the theme they had.
    let json = serde_json::json!({"schema_version": 2, "appearance": {"theme": "light"}});
    let settings = WorkspaceSettings::from_json(json).unwrap();
    assert_eq!(settings.appearance.theme, Theme::Light);
    assert_eq!(settings.appearance.interface_font, None);
}

#[test]
fn pages_round_trip_welcome_and_every_settings_section() {
    for section in SettingsSection::ALL {
        let json = serde_json::json!({"schema_version": 2, "page": {"settings": section.key()}});
        let settings = WorkspaceSettings::from_json(json).unwrap();
        assert_eq!(settings.page, Some(Page::Settings(section)));
        assert_eq!(settings.settings_section(), Some(section));
        assert!(!section.title().is_empty());
    }
    let json = serde_json::json!({"schema_version": 2, "page": "welcome"});
    let welcome = WorkspaceSettings::from_json(json).unwrap();
    assert_eq!(welcome.page, Some(Page::Welcome));
    assert_eq!(welcome.settings_section(), None);
    assert_eq!(WorkspaceSettings::default().page, None);
}

#[test]
fn recent_projects_put_the_newest_first_without_duplicates_and_keep_a_few() {
    let mut settings = WorkspaceSettings::default();
    settings.remember_project(&absolute("a"));
    settings.remember_project(&absolute("b"));
    settings.remember_project(&absolute("a"));
    assert_eq!(settings.recent_projects, vec![absolute("a"), absolute("b")]);
    // A relative path is not a project location and is not remembered.
    settings.remember_project(std::path::Path::new("relative"));
    assert_eq!(settings.recent_projects.len(), 2);
    for index in 0..MAX_RECENT_PROJECTS + 3 {
        settings.remember_project(&absolute(&format!("p{index}")));
    }
    assert_eq!(settings.recent_projects.len(), MAX_RECENT_PROJECTS);
    assert_eq!(
        settings.recent_projects[0],
        absolute(&format!("p{}", MAX_RECENT_PROJECTS + 2))
    );
    settings.validate().unwrap();
    // Saved and loaded back unchanged.
    let directory = TempDir::new().unwrap();
    let store = SettingsStore::new(directory.path().join("workspace.json"));
    store.save(&settings).unwrap();
    assert_eq!(
        store.load().unwrap().recent_projects,
        settings.recent_projects
    );
}
