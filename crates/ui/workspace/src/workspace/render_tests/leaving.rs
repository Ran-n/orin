// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/25 16:26:14.956458
//+ Revised: 	2026/11/28 18:15:10.538304
// -----------------------------------------------------------------------------

//! Quitting while a file is being saved, which waits for the save and then quits; and the
//! application told to quit past the window, which stops and saves without asking.

use super::{
    draw,
    folder::{edit_file, folder, open_folder},
    has, open,
};
use crate::{shared::SharedAccess, shutdown::recovery, workspace::Workspace};
use gpui::{Context, Entity, TestAppContext, VisualTestContext};
use orin_project::ProjectError;
use orin_settings::WorkspaceSettings;
use orin_ui_shared::editor::TextEditor;
use std::path::{Path, PathBuf};
use tempfile::TempDir;

/// A window with `a.rs` edited.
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

/// A window with `a.rs` edited, its save on its way to disk, and Orin asked to quit.
fn quitting(cx: &mut TestAppContext) -> (Entity<Workspace>, &mut VisualTestContext, [TempDir; 2]) {
    let (view, cx, folders) = edited(cx);
    with_editor(&view, cx, |editor, _| editor.saving = true);
    cx.update(|window, cx| {
        view.update(cx, |workspace, cx| {
            workspace.begin_shutdown("a test", window, cx)
        })
    });
    (view, cx, folders)
}

/// Quit the application, as macOS does from the Dock, after a change to the settings. `cx`
/// is freed by the quit and must not be used afterwards.
fn quit_past_the_window(view: &Entity<Workspace>, cx: &mut VisualTestContext) {
    view.update(cx, |workspace, cx| {
        Workspace::stop_when_the_app_quits(cx);
        workspace.edit_settings(cx, |settings| settings.markdown_preview = true);
    });
    // Quit through a copy of the application's context: GPUI frees the window's context in the
    // first step of a quit, and quitting through it read freed memory (a crash on Linux CI).
    let app = cx.cx.clone();
    app.quit();
}

fn saved_settings(store: &Path) -> Option<String> {
    std::fs::read_to_string(store.join("settings.json")).ok()
}

fn with_editor(
    view: &Entity<Workspace>,
    cx: &mut VisualTestContext,
    change: impl FnOnce(&mut TextEditor, &mut Context<TextEditor>),
) {
    view.update(cx, |workspace, cx| {
        let editor = workspace.code_view.read(cx).editor.clone();
        editor.expect("the editor").update(cx, change);
    });
}

/// The save reaches the disk, with the text as it was when it was asked for.
fn save_ends(view: &Entity<Workspace>, files: &TempDir, cx: &mut VisualTestContext) {
    std::fs::write(files.path().join("a.rs"), "edit text\n").expect("saved");
    view.update(cx, |workspace, cx| {
        let project = workspace.project_model.read(cx).project.clone();
        let file = project
            .expect("a folder is open")
            .read_file("a.rs".as_ref());
        let code = workspace.code_view.clone();
        code.update(cx, |code, cx| code.file_saved(file, cx));
    });
    cx.run_until_parked();
}

fn closing(view: &Entity<Workspace>, cx: &mut VisualTestContext) -> bool {
    view.read_with(cx, |workspace, cx| workspace.closing(cx))
}

fn error(view: &Entity<Workspace>, cx: &mut VisualTestContext) -> Option<String> {
    view.read_with(cx, |workspace, cx| workspace.error(cx).map(str::to_owned))
}

#[gpui::test]
fn regression_quitting_during_a_save_quits_once_it_is_saved(cx: &mut TestAppContext) {
    // The quit was refused over "unsaved edits" that were being saved, and then forgotten.
    let (view, cx, folders) = quitting(cx);
    assert!(!closing(&view, cx), "not before the save has ended");
    save_ends(&view, &folders[1], cx);
    assert!(closing(&view, cx));
    assert_eq!(error(&view, cx), None);
}

#[gpui::test]
fn regression_a_save_that_hangs_is_not_called_unsaved_edits(cx: &mut TestAppContext) {
    let (view, cx, _folders) = quitting(cx);
    let message = error(&view, cx).expect("it says what it waits for");
    assert!(!message.contains("unsaved"), "{message}");
    assert!(has(&draw(&view, 1440., cx), "discard-close"), "a way on");
}

#[gpui::test]
fn component_text_typed_during_the_save_holds_the_quit_as_unsaved(cx: &mut TestAppContext) {
    let (view, cx, folders) = quitting(cx);
    with_editor(&view, cx, |editor, cx| editor.replace(0..0, "more ", cx));
    save_ends(&view, &folders[1], cx);
    assert!(!closing(&view, cx));
    let message = error(&view, cx).expect("it says why");
    assert!(message.contains("unsaved edits"), "{message}");
}

#[gpui::test]
fn component_a_failed_save_keeps_the_window_open_and_says_why(cx: &mut TestAppContext) {
    let (view, cx, _folders) = quitting(cx);
    view.update(cx, |workspace, cx| {
        let code = workspace.code_view.clone();
        code.update(cx, |code, cx| {
            code.file_saved(Err(ProjectError::Conflict), cx)
        });
    });
    cx.run_until_parked();
    assert!(!closing(&view, cx));
    view.read_with(cx, |workspace, cx| {
        assert_eq!(workspace.held_in_banner(cx), None, "the save's own message");
    });
    // The edits are still there, and a later quit asks about them.
    cx.update(|window, cx| {
        view.update(cx, |workspace, cx| {
            workspace.begin_shutdown("a test", window, cx)
        })
    });
    let message = error(&view, cx).expect("it says why");
    assert!(message.contains("unsaved edits"), "{message}");
}

#[gpui::test]
fn component_the_end_of_the_session_waits_for_a_save_too(cx: &mut TestAppContext) {
    let (view, cx, folders) = quitting(cx);
    view.update(cx, |workspace, cx| {
        assert!(!workspace.session_may_end(cx));
    });
    save_ends(&view, &folders[1], cx);
    assert!(closing(&view, cx));
}

#[gpui::test]
fn regression_an_application_told_to_quit_keeps_unsaved_text_and_the_settings(
    cx: &mut TestAppContext,
) {
    // Only the window was listened to: what wasn't saved yet was lost.
    let (view, cx, folders) = edited(cx);
    quit_past_the_window(&view, cx);
    let saved = saved_settings(folders[0].path()).expect("the settings were saved");
    assert!(saved.contains("\"markdown_preview\": true"), "{saved}");
    let kept = recovery::pending(&folders[0].path().join(recovery::FOLDER)).expect("checked");
    let text = std::fs::read_to_string(kept.expect("a copy was kept")).expect("it reads back");
    assert_eq!(text, "edit text\n");
}

#[gpui::test]
fn component_a_quit_that_has_cleaned_up_does_not_do_it_again(cx: &mut TestAppContext) {
    let (view, cx, folders) = edited(cx);
    view.update(cx, |workspace, cx| {
        workspace
            .shared
            .update(cx, |shared, _| shared.closing = true)
    });
    quit_past_the_window(&view, cx);
    assert_eq!(saved_settings(folders[0].path()), None);
    assert!(!folders[0].path().join(recovery::FOLDER).exists());
}
