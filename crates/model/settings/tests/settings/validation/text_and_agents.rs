// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 13:03:19.058119
//+ Revised: 	2026/11/25 19:50:55.530058
// -----------------------------------------------------------------------------

//! Font names, recent projects and agent options: bounded, and only what Orin could have written.

use super::super::*;
use std::collections::BTreeMap;

#[test]
fn font_names_must_be_plain_and_bounded() {
    let long = "F".repeat(Appearance::MAX_FONT_NAME + 1);
    for name in ["", "   ", "Bad\nName", long.as_str()] {
        let mut settings = WorkspaceSettings::default();
        settings.appearance.code_font = Some(name.to_owned());
        assert!(
            matches!(
                settings.validate(),
                Err(SettingsError::Invalid("font name"))
            ),
            "{name:?}"
        );
    }
    let mut settings = WorkspaceSettings::default();
    settings.appearance.interface_font = Some("Segoe UI Variable".into());
    settings.appearance.code_font = Some("Cascadia Code".into());
    settings.validate().unwrap();
}

#[test]
fn damaged_recent_projects_are_rejected() {
    let relative = WorkspaceSettings {
        recent_projects: vec![PathBuf::from("relative")],
        ..WorkspaceSettings::default()
    };
    let too_many = WorkspaceSettings {
        recent_projects: (0..=MAX_RECENT_PROJECTS)
            .map(|i| absolute(&i.to_string()))
            .collect(),
        ..WorkspaceSettings::default()
    };
    for settings in [relative, too_many] {
        assert!(matches!(
            settings.validate(),
            Err(SettingsError::Invalid("recent projects"))
        ));
    }
}

#[test]
fn agent_options_are_bounded() {
    let valid = fixed_settings();
    valid.validate().unwrap();
    let with = |provider: &str, id: String, value: String| {
        let mut settings = WorkspaceSettings::default();
        settings
            .agent_options
            .entry(provider.into())
            .or_default()
            .insert(id, value);
        settings
    };
    let long = "x".repeat(MAX_AGENT_OPTION_TEXT + 1);
    let mut too_many = WorkspaceSettings::default();
    let options = too_many.agent_options.entry("codex".into()).or_default();
    for index in 0..=MAX_AGENT_OPTIONS {
        options.insert(format!("option{index}"), "value".into());
    }
    let mut too_many_agents = WorkspaceSettings::default();
    for index in 0..=MAX_AGENTS {
        let agent = format!("agent{index}");
        too_many_agents.agent_options.insert(agent, BTreeMap::new());
    }
    for settings in [
        with("", "model".into(), "x".into()),
        with(&long, "model".into(), "x".into()),
        with("claude", String::new(), "x".into()),
        with("claude", "model".into(), String::new()),
        with("claude", "model".into(), long.clone()),
        too_many,
        too_many_agents,
    ] {
        assert!(matches!(
            settings.validate(),
            Err(SettingsError::Invalid("agent options"))
        ));
    }
}

#[test]
fn only_an_agent_orin_knows_can_be_the_selected_one() {
    for agent in AGENT_IDS {
        let settings = WorkspaceSettings {
            selected_provider: agent.into(),
            ..WorkspaceSettings::default()
        };
        settings.validate().unwrap();
    }
    let unknown = WorkspaceSettings {
        selected_provider: "unknown".into(),
        ..WorkspaceSettings::default()
    };
    assert!(matches!(
        unknown.validate(),
        Err(SettingsError::Invalid("selected_provider"))
    ));
}
