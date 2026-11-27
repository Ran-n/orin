// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/24 04:58:45.460263
//+ Revised: 	2026/11/25 19:51:12.503114
// -----------------------------------------------------------------------------

//! The start-up notice about unsaved text kept in recovery copies: it shows while copies are new,
//! Dismiss hides it at once, and its buttons are drawn.

use super::{
    double_click, draw,
    folder::{edit_file, folder, open_folder, start_workers},
    has, open,
};
use crate::{
    folders::testing,
    shared::SharedAccess,
    shutdown::recovery::{self, Unsaved},
};
use gpui::{Modifiers, TestAppContext, point, px};
use orin_settings::WorkspaceSettings;
use std::path::{Path, PathBuf};
use tempfile::TempDir;

/// Keep a copy of unsaved text beside the window's settings, as the session end does.
fn keep_copy(store: &TempDir) {
    let unsaved = Unsaved {
        file: Path::new("a.rs"),
        text: "typed",
    };
    recovery::keep(&store.path().join(recovery::FOLDER), 0, &unsaved).expect("the copy is kept");
}

#[gpui::test]
fn regression_a_new_copy_shows_the_notice_until_dismissed(cx: &mut TestAppContext) {
    let (view, cx, store) = open(WorkspaceSettings::default(), cx);
    start_workers(&view, cx);
    keep_copy(&store);
    let pending = recovery::pending(&store.path().join(recovery::FOLDER)).expect("checked");
    view.update(cx, |workspace, cx| workspace.recovery_checked(pending, cx));
    let shown = draw(&view, 1440., cx);
    assert!(has(&shown, "dismiss-recovery"), "{shown:?}");
    assert!(has(&shown, "show-recovery-folder"), "{shown:?}");
    view.update(cx, |workspace, cx| workspace.dismiss_recovery(cx));
    assert!(!has(&draw(&view, 1440., cx), "dismiss-recovery"));
}

#[gpui::test]
fn regression_a_forced_session_end_keeps_the_text_of_an_open_folders_file(cx: &mut TestAppContext) {
    // On Windows an open folder's path begins with `\\?\`, and no file name may hold a `?`: the
    // copy couldn't be written, and the edits were lost.
    let settings = WorkspaceSettings {
        selected_file: Some(PathBuf::from("a.rs")),
        ..WorkspaceSettings::default()
    };
    let (view, cx, store) = open(settings, cx);
    let files = folder();
    open_folder(&view, files.path(), cx);
    edit_file(&view, 0, cx);
    view.update(cx, |workspace, cx| workspace.end_session(cx));
    let kept = recovery::pending(&store.path().join(recovery::FOLDER)).expect("checked");
    let text = std::fs::read_to_string(kept.expect("a copy was kept")).expect("it reads back");
    assert_eq!(text, "edit text\n");
}

#[gpui::test]
fn component_show_folder_shows_the_newest_copy(cx: &mut TestAppContext) {
    let (view, cx, store) = open(WorkspaceSettings::default(), cx);
    keep_copy(&store);
    let pending = recovery::pending(&store.path().join(recovery::FOLDER)).expect("checked");
    let newest = pending.clone().expect("a copy");
    cx.update(|_, cx| testing::install(Ok(None), cx));
    view.update(cx, |workspace, cx| workspace.recovery_checked(pending, cx));
    draw(&view, 1440., cx);
    let button = view.read_with(cx, |workspace, _| {
        workspace.controls.borrow()["show-recovery-folder"].clone()
    });
    let middle = point(
        px(button.x + button.width / 2.),
        px(button.y + button.height / 2.),
    );
    cx.simulate_click(middle, Modifiers::default());
    assert_eq!(cx.update(|_, cx| testing::all_shown(cx)), [newest]);
    assert!(
        has(&draw(&view, 1440., cx), "dismiss-recovery"),
        "looking is not dismissing"
    );
}

#[gpui::test]
fn unit_no_copies_means_no_notice(cx: &mut TestAppContext) {
    let (view, cx, _store) = open(WorkspaceSettings::default(), cx);
    view.update(cx, |workspace, cx| workspace.recovery_checked(None, cx));
    assert!(!has(&draw(&view, 1440., cx), "dismiss-recovery"));
}

#[gpui::test]
fn regression_a_double_click_on_the_errors_close_leaves_the_notice(cx: &mut TestAppContext) {
    // The notice moved up under the pointer, and the second press dismissed it unread.
    let (view, cx, _store) = open(WorkspaceSettings::default(), cx);
    view.update(cx, |workspace, cx| {
        workspace.fail("The settings file can't be read.", cx);
        workspace.recovery_checked(Some(PathBuf::from("copy")), cx);
    });
    double_click(&view, "dismiss-error", cx);
    view.read_with(cx, |workspace, cx| {
        assert_eq!(workspace.error(cx), None, "the first press closed it");
        assert!(workspace.recovery_notice.is_some(), "not seen yet");
    });
}
