/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/23 17:22:34.577955
+ Revised: 	2026/12/27 05:07:08.613370
*/

//! What the window says and offers while something is held up: unsaved edits at closing or at the
//! end of the session, and settings that aren't being saved.

use super::{
    draw,
    folder::{answer_all, edit_file, folder, open_folder, start_workers},
    has, open,
    steps::split_groups,
};
use crate::{
    shared::SharedAccess,
    workspace::{Held, SettingsFile, Workspace},
};
use gpui::{Entity, TestAppContext, VisualTestContext};
use orin_i18n::{Language, current, within};
use orin_settings::WorkspaceSettings;
use std::{
    path::PathBuf,
    time::{Duration, Instant},
};
use tempfile::TempDir;

/// A window with `a.rs` open and edited.
fn edited(cx: &mut TestAppContext) -> (Entity<Workspace>, &mut VisualTestContext, [TempDir; 2]) {
    let settings = WorkspaceSettings {
        selected_file: Some(PathBuf::from("a.rs")),
        ..WorkspaceSettings::default()
    };
    let (view, cx, store) = open(settings, cx);
    let files = folder();
    open_folder(&view, files.path(), cx);
    edit_file(&view, 0, cx);
    (view, cx, [store, files])
}

fn quit(view: &Entity<Workspace>, cx: &mut VisualTestContext) {
    cx.update(|window, cx| {
        view.update(cx, |workspace, cx| {
            workspace.begin_shutdown("a test", window, cx)
        })
    });
}

fn error(view: &Entity<Workspace>, cx: &mut VisualTestContext) -> Option<String> {
    view.read_with(cx, |workspace, cx| workspace.error(cx).map(str::to_owned))
}

#[gpui::test]
fn regression_discard_is_offered_only_while_closing_is_held(cx: &mut TestAppContext) {
    let (view, cx, _folders) = edited(cx);
    view.update(cx, |workspace, cx| workspace.fail("Something else.", cx));
    assert!(!has(&draw(&view, 1440., cx), "discard-close"));
    quit(&view, cx);
    assert!(has(&draw(&view, 1440., cx), "discard-close"));
    view.update(cx, |workspace, cx| workspace.fail("Something else.", cx));
    let ids = draw(&view, 1440., cx);
    assert!(
        !has(&ids, "discard-close"),
        "another message took its place"
    );
}

#[gpui::test]
fn regression_saving_the_edits_clears_what_they_held_up(cx: &mut TestAppContext) {
    let (view, cx, folders) = edited(cx);
    quit(&view, cx);
    assert!(error(&view, cx).is_some());
    view.update(cx, |workspace, cx| {
        let project = workspace.project_model.read(cx).project.clone();
        let project = project.expect("a folder is open");
        std::fs::write(folders[1].path().join("a.rs"), "edit text\n").expect("saved");
        let file = project.read_file("a.rs".as_ref());
        let editor = workspace.code_view.read(cx).editor.clone();
        editor.expect("the editor").update(cx, |editor, cx| {
            editor.accept_saved(file.expect("the file"), cx)
        });
    });
    cx.run_until_parked();
    assert_eq!(error(&view, cx), None);
    view.read_with(cx, |workspace, _| assert_eq!(workspace.held, None));
}

/// Check the first group's file, as a change in the folder does.
fn observe(view: &Entity<Workspace>, cx: &mut VisualTestContext) {
    observe_group(view, 0, cx);
}

/// Check `group`'s file, as a change in the folder does.
fn observe_group(view: &Entity<Workspace>, group: usize, cx: &mut VisualTestContext) {
    view.update(cx, |workspace, cx| {
        let project = workspace.project_model.read(cx).project.clone();
        let project = project.expect("a folder is open");
        let path = workspace.settings(cx).document_file(group).cloned();
        let file = project.read_file(&path.expect("the group has a file open"));
        let code = workspace.code_view_for(group).clone();
        code.update(cx, |code, cx| code.observed_file(file, cx));
    });
}

#[gpui::test]
fn regression_a_change_on_disk_known_already_leaves_discard_offered(cx: &mut TestAppContext) {
    // Any change in the folder said again that the file had changed, in place of the offer.
    let (view, cx, folders) = edited(cx);
    std::fs::write(folders[1].path().join("a.rs"), "elsewhere\n").expect("written");
    observe(&view, cx);
    assert!(error(&view, cx).is_some(), "said");
    quit(&view, cx);
    observe(&view, cx);
    view.read_with(cx, |workspace, cx| {
        assert_eq!(workspace.held_in_banner(cx), Some(&Held::Quit));
    });
}

#[gpui::test]
fn regression_unsaved_edits_hold_the_end_of_the_session(cx: &mut TestAppContext) {
    let (view, cx, _folders) = edited(cx);
    view.update(cx, |workspace, cx| {
        assert!(!workspace.session_may_end(cx));
        assert_eq!(workspace.held, Some(Held::Quit));
    });
    assert!(has(&draw(&view, 1440., cx), "discard-close"));
}

#[gpui::test]
fn regression_the_end_of_the_session_saves_before_it_answers(cx: &mut TestAppContext) {
    let (view, cx, store) = open(WorkspaceSettings::default(), cx);
    start_workers(&view, cx);
    view.update(cx, |workspace, cx| {
        workspace.edit_settings(cx, |settings| settings.markdown_preview = true);
        assert!(workspace.session_may_end(cx));
        workspace.end_session(cx);
    });
    let saved = std::fs::read_to_string(store.path().join("settings.json"));
    let saved = saved.expect("the settings were saved");
    assert!(saved.contains("\"markdown_preview\": true"), "{saved}");
}

#[gpui::test]
fn regression_the_end_of_the_session_waits_for_a_quit_already_cleaning_up(cx: &mut TestAppContext) {
    let (view, cx, _store) = open(WorkspaceSettings::default(), cx);
    let (done, cleaned) = std::sync::mpsc::channel();
    let cleanup_time = std::time::Duration::from_millis(200);
    let cleanup = std::thread::spawn(move || {
        std::thread::sleep(cleanup_time);
        done.send(())
    });
    let started = std::time::Instant::now();
    view.update(cx, |workspace, cx| {
        workspace
            .shared
            .update(cx, |shared, _| shared.closing = true);
        workspace.quitting.cleaned = Some(cleaned);
        workspace.end_session(cx);
    });
    assert!(started.elapsed() >= cleanup_time / 2, "it waited");
    let heard = cleanup.join().expect("the cleanup ends");
    heard.expect("the end of the cleanup was listened for");
}

#[gpui::test]
fn regression_retry_saving_stays_after_the_banner_is_dismissed(cx: &mut TestAppContext) {
    let (view, cx, _store) = open(WorkspaceSettings::default(), cx);
    assert!(!has(&draw(&view, 1440., cx), "retry-saving"));
    view.update(cx, |workspace, cx| {
        workspace.settings_file = SettingsFile::SaveFailed;
        workspace.clear_error(cx);
        cx.notify();
    });
    assert!(has(&draw(&view, 1440., cx), "retry-saving"));
    view.update(cx, |workspace, cx| workspace.retry_saving(cx));
    assert!(
        !has(&draw(&view, 1440., cx), "retry-saving"),
        "saving again"
    );
}

#[gpui::test]
fn regression_opening_a_folder_keeps_the_notice_that_nothing_is_saved(cx: &mut TestAppContext) {
    let (view, cx, _store) = open(WorkspaceSettings::default(), cx);
    let files = folder();
    start_workers(&view, cx);
    view.update(cx, |workspace, cx| {
        workspace.settings_file = SettingsFile::Unread;
        workspace.fail("The settings file can't be read.", cx);
        workspace.open_project(files.path().to_owned(), cx);
    });
    assert!(error(&view, cx).is_some_and(|error| error.contains("settings file")));
}

#[gpui::test]
fn regression_a_repaired_files_shortcuts_are_bound_at_once(cx: &mut TestAppContext) {
    let (view, cx, _store) = open(WorkspaceSettings::default(), cx);
    draw(&view, 1440., cx);
    let mut stored = WorkspaceSettings::default();
    let keys = vec!["ctrl-alt-t".to_owned()];
    stored
        .keymap
        .overrides
        .insert("toggle_terminal".into(), keys);
    view.update(cx, |workspace, cx| {
        workspace.settings_reread(Ok(stored), cx)
    });
    cx.simulate_keystrokes("ctrl-alt-t");
    view.read_with(cx, |workspace, cx| {
        assert!(workspace.settings(cx).layout.terminal_open)
    });
}

#[gpui::test]
fn regression_a_repaired_files_tool_folders_are_searched_at_once(cx: &mut TestAppContext) {
    // Settings listed the folder while its agents stayed greyed out until the next start.
    let (view, cx, store) = open(WorkspaceSettings::default(), cx);
    start_workers(&view, cx);
    let tools = store.path().join("tools");
    std::fs::create_dir(&tools).expect("a folder");
    let stored = WorkspaceSettings {
        tool_directories: vec![tools.clone()],
        ..WorkspaceSettings::default()
    };
    view.update(cx, |workspace, cx| {
        workspace.settings_reread(Ok(stored), cx)
    });
    view.read_with(cx, |workspace, cx| {
        let path = workspace.agent_list.read(cx).environment.path.clone();
        let searched: Vec<PathBuf> = std::env::split_paths(&path.expect("a path")).collect();
        assert!(searched.contains(&tools), "{searched:?}");
    });
}

#[gpui::test]
fn regression_settling_one_groups_conflict_keeps_the_others_warning(cx: &mut TestAppContext) {
    // Both groups share the banner: it went with the first conflict and wasn't said again.
    let (view, cx, _store) = open(split_groups(), cx);
    let files = folder();
    open_folder(&view, files.path(), cx);
    for (group, file) in ["a.rs", "b.md"].into_iter().enumerate() {
        edit_file(&view, group, cx);
        std::fs::write(files.path().join(file), "elsewhere\n").expect("written");
        observe_group(&view, group, cx);
    }
    let said = error(&view, cx);
    assert!(said.is_some(), "both are in conflict");
    let editor = view.read_with(cx, |workspace, cx| {
        workspace.code_view.read(cx).editor.clone()
    });
    editor
        .expect("the first group's editor")
        .update(cx, |editor, cx| editor.undo(cx));
    observe_group(&view, 0, cx);
    cx.run_until_parked();
    assert_eq!(error(&view, cx), said, "the second group still is");
    let editor = view.read_with(cx, |workspace, cx| {
        workspace.code_view_2.read(cx).editor.clone()
    });
    editor
        .expect("the second group's editor")
        .update(cx, |editor, cx| editor.undo(cx));
    observe_group(&view, 1, cx);
    cx.run_until_parked();
    assert_eq!(error(&view, cx), None, "neither is");
}

#[gpui::test]
fn regression_a_repaired_files_language_is_spoken_at_once(cx: &mut TestAppContext) {
    // The window went on in the other one, and choosing the file's own in the list did nothing.
    within(Language::English, || {
        let (view, cx, _store) = open(WorkspaceSettings::default(), cx);
        let stored = WorkspaceSettings {
            language: Some(Language::Galician),
            ..WorkspaceSettings::default()
        };
        view.update(cx, |workspace, cx| {
            workspace.settings_reread(Ok(stored), cx)
        });
        assert_eq!(current(), Language::Galician);
    });
}

/// Settings a later Orin wrote, over those this one keeps in `store`.
fn write_newer_settings(store: &TempDir) {
    let newer = serde_json::json!({"schema_version": orin_settings::SCHEMA_VERSION + 1});
    let file = store.path().join("settings.json");
    std::fs::write(file, newer.to_string()).expect("the settings file");
}

#[gpui::test]
fn regression_a_newer_orins_file_met_by_a_save_or_a_retry_is_checked_for(cx: &mut TestAppContext) {
    // Only the start and the account's preferences did; the window named the file and no more.
    for met_by in [SettingsFile::Saving, SettingsFile::Unread] {
        let (view, cx, store) = open(WorkspaceSettings::default(), cx);
        start_workers(&view, cx);
        write_newer_settings(&store);
        view.update(cx, |workspace, cx| {
            workspace.settings_file = met_by;
            if met_by == SettingsFile::Unread {
                workspace.retry_saving(cx);
            } else {
                workspace.shared.as_mut(cx).dirty = Some(Instant::now() - Duration::from_secs(1));
                workspace.save_if_ready(cx);
            }
        });
        answer_all(&view, cx);
        view.read_with(cx, |workspace, cx| {
            assert!(workspace.error(cx).is_some(), "{met_by:?}");
            assert!(
                workspace.update_bar.read(cx).needs_a_newer_orin(),
                "{met_by:?}"
            );
        });
    }
}
