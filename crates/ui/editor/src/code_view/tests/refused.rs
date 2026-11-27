// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/25 16:28:21.646580
//+ Revised: 	2026/11/26 20:06:55.647699
// -----------------------------------------------------------------------------

//! Reads the workspace was too busy to start, with no workers or a full queue, and how they are
//! asked again once the folder's changes settle.

use super::fixture::opened;
use crate::{
    code_view::{Answer, Follow},
    project_model::Saving,
    shared::SharedAccess,
};
use gpui::TestAppContext;
use orin_settings::ViewerMode;
use std::time::{Duration, Instant};

#[gpui::test]
fn regression_a_refused_read_says_so_instead_of_loading_for_ever(cx: &mut TestAppContext) {
    // The read never started, but the view waited for its answer.
    let opened = opened(cx, "before");
    // No workers take the read.
    opened.code.update(cx, |code, cx| {
        code.select_file("other.rs".into(), cx);
        assert_eq!(code.answer, Answer::Failed);
        assert!(code.content.contains("busy"), "{}", code.content);
        assert_eq!(
            code.showing.shown, None,
            "asked for again by the next check"
        );
    });
    // Said once, where the file would be; the banner said it too.
    opened
        .shared
        .read_with(cx, |shared, _| assert_eq!(shared.error, None));
}

#[gpui::test]
fn regression_a_refused_diff_does_not_keep_the_one_before(cx: &mut TestAppContext) {
    // The unstaged changes stayed under Staged.
    let opened = opened(cx, "before");
    opened.code.update(cx, |code, cx| {
        code.set_viewer_mode(ViewerMode::Unstaged, cx);
        code.diff_loaded(Ok("+unstaged".into()), cx);
        code.set_viewer_mode(ViewerMode::Staged, cx);
        assert_eq!(code.answer, Answer::Failed);
        assert!(!code.content.contains("unstaged"), "{}", code.content);
    });
}

#[gpui::test]
fn component_a_refused_refresh_keeps_the_diff_on_screen(cx: &mut TestAppContext) {
    let opened = opened(cx, "before");
    opened.code.update(cx, |code, cx| {
        code.set_viewer_mode(ViewerMode::Unstaged, cx);
        code.diff_loaded(Ok("+unstaged".into()), cx);
        code.refresh_selected_file(cx);
        assert_eq!(code.answer, Answer::Arrived);
        assert_eq!(&*code.content, "+unstaged");
    });
}

#[gpui::test]
fn regression_a_refused_diff_keeps_the_unsaved_file_open_for_the_next_check(
    cx: &mut TestAppContext,
) {
    // The refused read forgot which file was shown, so closing it counted as already followed and
    // the next check of the same file said its edits were in the way.
    let opened = opened(cx, "before");
    opened.code.update(cx, |code, cx| {
        let editor = code.editor.clone().expect("the open file's editor");
        editor.update(cx, |editor, cx| editor.replace(0..6, "edited", cx));
        code.set_viewer_mode(ViewerMode::Unstaged, cx);
        assert_eq!(code.answer, Answer::Failed);
        assert_eq!(code.show_document_if_changed(cx), Follow::Followed);
    });
}

#[gpui::test]
fn regression_a_refused_read_drops_the_answer_to_the_read_before(cx: &mut TestAppContext) {
    // The file asked for before arrived afterwards and opened under the new tab.
    let opened = opened(cx, "before");
    opened.code.update(cx, |code, cx| {
        let awaited = code.showing.file_generation;
        code.select_file("other.rs".into(), cx);
        assert!(code.showing.file_generation > awaited);
    });
}

#[gpui::test]
fn regression_a_refused_refresh_is_asked_again_once_changes_settle(cx: &mut TestAppContext) {
    // A banner said so and stayed after the file was read again; now it is just read again.
    let opened = opened(cx, "before");
    let (workers, release) = orin_process::testing::full_workers();
    opened
        .shared
        .update(cx, |shared, _| shared.workers = Some(workers));
    opened.code.update(cx, |code, cx| {
        code.set_viewer_mode(ViewerMode::Unstaged, cx);
        code.diff_loaded(Ok("+unstaged".into()), cx);
        code.refresh_selected_file(cx);
        assert_eq!(code.error(cx), None);
        assert!(code.project.read(cx).settling(), "asked again");
    });
    drop(release);
    opened.stop_workers(cx);
}

#[gpui::test]
fn regression_a_refused_refresh_leaves_a_warning_already_shown(cx: &mut TestAppContext) {
    // Its banner took the place of the outside-change warning, which then never came back.
    let opened = opened(cx, "before");
    opened.code.update(cx, |code, cx| {
        code.set_viewer_mode(ViewerMode::Unstaged, cx);
        code.diff_loaded(Ok("+unstaged".into()), cx);
        code.fail("main.rs changed on disk.", cx);
        code.refresh_selected_file(cx);
        assert_eq!(code.error(cx), Some("main.rs changed on disk."));
    });
}

#[gpui::test]
fn regression_a_refused_read_is_asked_again_once_changes_settle(cx: &mut TestAppContext) {
    // "Select the file again" stayed for a read nobody would ask for, as when a file turned
    // readable again and the read that followed was refused.
    let opened = opened(cx, "before");
    let (workers, release) = orin_process::testing::full_workers();
    opened
        .shared
        .update(cx, |shared, _| shared.workers = Some(workers));
    opened.code.update(cx, |code, cx| {
        code.select_file("other.rs".into(), cx);
        assert_eq!(code.answer, Answer::Failed);
        assert!(code.project.read(cx).settling(), "asked again");
    });
    drop(release);
    opened.stop_workers(cx);
}

#[gpui::test]
fn regression_a_refused_refresh_by_hand_keeps_the_diff_on_screen(cx: &mut TestAppContext) {
    // Refresh read a diff as a newly chosen file: refused, "Select the file again" took its place.
    let opened = opened(cx, "before");
    let (workers, release) = orin_process::testing::full_workers();
    opened
        .shared
        .update(cx, |shared, _| shared.workers = Some(workers));
    opened.code.update(cx, |code, cx| {
        code.set_viewer_mode(ViewerMode::Unstaged, cx);
        code.diff_loaded(Ok("+unstaged".into()), cx);
        code.refresh(cx);
        assert_eq!(&*code.content, "+unstaged");
        assert!(code.project.read(cx).settling(), "asked again");
    });
    drop(release);
    opened.stop_workers(cx);
}

#[gpui::test]
fn regression_a_refused_refresh_is_made_once_changes_settle(cx: &mut TestAppContext) {
    // Only that a retry was due was ever checked, not that the diff was read again.
    let opened = opened(cx, "before");
    let (workers, release) = orin_process::testing::full_workers();
    opened
        .shared
        .update(cx, |shared, _| shared.workers = Some(workers));
    let asked = opened.code.update(cx, |code, cx| {
        code.set_viewer_mode(ViewerMode::Unstaged, cx);
        code.diff_loaded(Ok("+unstaged".into()), cx);
        code.refresh_selected_file(cx);
        code.showing.file_generation
    });
    drop(release);
    opened.start_workers(cx);
    let project = opened.code.read_with(cx, |code, _| code.project.clone());
    project.update(cx, |model, cx| {
        model.poll_watch_at(Saving::Idle, Instant::now() + Duration::from_secs(60), cx)
    });
    cx.run_until_parked();
    let now = opened
        .code
        .read_with(cx, |code, _| code.showing.file_generation);
    assert!(now > asked, "read again");
    opened.stop_workers(cx);
}
