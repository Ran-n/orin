/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/23 18:18:26.230468
+ Revised: 	2026/12/27 05:07:08.984313
*/

//! Laying this session over a settings file that was repaired while Orin ran.

use orin_settings::WorkspaceSettings;

/// A repaired settings file's preferences, with what this session has open laid over them, so
/// the window, project, and file don't jump when saving resumes.
pub(super) fn session_over_stored(
    mut stored: WorkspaceSettings,
    session: &WorkspaceSettings,
) -> WorkspaceSettings {
    lay_session_over(&mut stored, session);
    if let Some(project) = &session.project {
        stored.remember_project(&orin_process::launch::native_path(project));
    }
    stored
}

/// Copies what this session has open, and where its window is, over the stored preferences.
fn lay_session_over(stored: &mut WorkspaceSettings, session: &WorkspaceSettings) {
    stored.project.clone_from(&session.project);
    stored.open_projects.clone_from(&session.open_projects);
    stored.selected_file.clone_from(&session.selected_file);
    stored.viewer_mode = session.viewer_mode;
    stored.editor_cursor = session.editor_cursor;
    // Which files are open in which group is this session's, like the files themselves.
    stored
        .layout
        .workbench
        .groups
        .clone_from(&session.layout.workbench.groups);
    stored.layout.mission.showing_agent = session.layout.mission.showing_agent;
    stored
        .expanded_folders
        .clone_from(&session.expanded_folders);
    stored.scroll_lines.clone_from(&session.scroll_lines);
    stored.tree_row = session.tree_row;
    stored.page = session.page;
    stored.active_session = session.active_session;
    stored.width = session.width;
    stored.height = session.height;
    stored.position = session.position;
    stored.position_scale = session.position_scale;
    stored.maximized = session.maximized;
    // One is only set here when it was chosen since the start, after what the file holds.
    stored.language = session.language.or(stored.language);
}

#[cfg(test)]
mod tests {
    use super::session_over_stored;
    use orin_i18n::Language;
    use orin_settings::WorkspaceSettings;
    use std::path::PathBuf;

    #[test]
    fn regression_a_repaired_file_keeps_this_sessions_open_tabs() {
        let mut stored = WorkspaceSettings::default();
        stored.layout.workbench.groups.tabs[0] = vec![PathBuf::from("old.rs")];
        let mut session = WorkspaceSettings::default();
        session.layout.workbench.groups.tabs[0] = vec![PathBuf::from("open.rs")];
        let merged = session_over_stored(stored, &session);
        let tabs = &merged.layout.workbench.groups.tabs[0];
        assert_eq!(tabs, &[PathBuf::from("open.rs")]);
    }

    #[test]
    fn regression_a_repaired_file_keeps_the_agent_mission_control_shows() {
        // It is never stored, so the window jumped from the agent's tab to All agents.
        let mut session = WorkspaceSettings::default();
        session.layout.mission.showing_agent = true;
        let merged = session_over_stored(WorkspaceSettings::default(), &session);
        assert!(merged.layout.mission.showing_agent);
    }

    #[test]
    fn regression_a_language_chosen_before_the_repair_is_kept() {
        let speaking = |language| WorkspaceSettings {
            language,
            ..WorkspaceSettings::default()
        };
        let (english, galician) = (Some(Language::English), Some(Language::Galician));
        for (stored, session, kept) in [
            (galician, None, galician),
            (None, galician, galician),
            (english, galician, galician),
        ] {
            let merged = session_over_stored(speaking(stored), &speaking(session));
            assert_eq!(merged.language, kept);
        }
    }

    #[test]
    fn unit_a_repaired_file_keeps_its_preferences_under_the_open_session() {
        let mut stored = WorkspaceSettings::default();
        stored.appearance.text_size = 18.;
        stored.updates.check_automatically = false;
        stored.recent_projects = vec![PathBuf::from("/old")];
        stored.width = 1200.;
        let session = WorkspaceSettings {
            width: 1600.,
            selected_file: Some(PathBuf::from("README.md")),
            ..WorkspaceSettings::default()
        };
        let merged = session_over_stored(stored, &session);
        assert_eq!(
            merged.appearance.text_size, 18.,
            "the repaired preference stays"
        );
        assert!(!merged.updates.check_automatically);
        assert_eq!(merged.recent_projects, vec![PathBuf::from("/old")]);
        assert_eq!(merged.width, 1600., "the open window keeps its size");
        assert_eq!(merged.selected_file, Some(PathBuf::from("README.md")));
    }
}
