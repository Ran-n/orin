// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/25 16:28:21.583390
//+ Revised: 	2026/11/26 20:30:36.976267
// -----------------------------------------------------------------------------

//! An open file or diff that can't be read: said once, and taken back when it can be.

use super::fixture::{chosen, message, missing, opened};
use crate::{code_view::Answer, project_errors::project_error_message};
use gpui::TestAppContext;
use orin_project::ProjectError;
use orin_settings::ViewerMode;

#[gpui::test]
fn regression_a_file_that_is_gone_is_said_once(cx: &mut TestAppContext) {
    // The banner came back with every change on disk, however often it was dismissed.
    let opened = opened(cx, "before");
    opened.observe(Err(missing()), cx);
    assert_eq!(opened.banner(cx), Some(message()));
    opened.dismiss(cx);
    opened.observe(Err(missing()), cx);
    assert_eq!(opened.banner(cx), None);
    opened.observe(Err(ProjectError::Binary), cx);
    assert!(opened.banner(cx).is_some(), "another reason is said");
}

#[gpui::test]
fn regression_a_file_that_comes_back_takes_its_error_away(cx: &mut TestAppContext) {
    // With the same text nothing had changed, so the banner stayed.
    let opened = opened(cx, "before");
    let file = opened.code.read_with(cx, |code, cx| {
        let editor = code.editor.as_ref().unwrap().read(cx);
        editor.document().unwrap().original().clone()
    });
    opened.observe(Err(missing()), cx);
    opened.observe(Ok(file.clone()), cx);
    assert_eq!(opened.banner(cx), None);
    opened.observe(Err(missing()), cx);
    assert_eq!(opened.banner(cx), Some(message()), "gone again");
    opened
        .shared
        .update(cx, |shared, cx| shared.fail("Other", cx));
    opened.observe(Ok(file), cx);
    assert_eq!(opened.banner(cx).as_deref(), Some("Other"), "kept");
}

#[gpui::test]
fn regression_a_file_first_read_once_it_appears(cx: &mut TestAppContext) {
    // "Could not be read" stayed until the file was chosen again.
    let opened = chosen(cx);
    opened
        .code
        .update(cx, |code, cx| code.file_loaded(Err(missing()), cx));
    opened.dismiss(cx);
    opened.observe(Err(missing()), cx);
    assert_eq!(opened.banner(cx), None, "said already");
    opened.start_workers(cx);
    let file = opened.written("here");
    opened.observe(Ok(file.clone()), cx);
    assert_eq!(opened.answer(cx), Answer::Awaited, "being read");
    opened
        .code
        .update(cx, |code, cx| code.file_loaded(Ok(file), cx));
    assert_eq!(opened.answer(cx), Answer::Arrived);
    opened.stop_workers(cx);
}

#[gpui::test]
fn regression_a_diff_that_cannot_be_read_is_said_once(cx: &mut TestAppContext) {
    // Its banner came back with every change on disk too.
    let opened = opened(cx, "before");
    let failed = || Err(ProjectError::Git("failure under test".into()));
    opened.code.update(cx, |code, cx| {
        code.set_viewer_mode(ViewerMode::Unstaged, cx);
        code.diff_loaded(failed(), cx);
    });
    assert!(opened.banner(cx).is_some());
    opened.dismiss(cx);
    opened
        .code
        .update(cx, |code, cx| code.diff_loaded(failed(), cx));
    assert_eq!(opened.banner(cx), None);
    opened.shared.update(cx, |shared, cx| {
        let said = project_error_message(&ProjectError::Git(String::new()));
        shared.fail(said, cx);
    });
    opened
        .code
        .update(cx, |code, cx| code.diff_loaded(Ok("+a".into()), cx));
    assert_eq!(opened.banner(cx), None, "it can be read now");
}

#[gpui::test]
fn regression_a_file_that_cant_be_shown_is_not_said_once_another_is_read(cx: &mut TestAppContext) {
    // The banner went on saying the file before couldn't be shown after the next one opened.
    let opened = chosen(cx);
    opened.code.update(cx, |code, cx| {
        code.file_loaded(Err(ProjectError::Binary), cx)
    });
    assert!(opened.banner(cx).is_some(), "said");
    opened.start_workers(cx);
    opened
        .code
        .update(cx, |code, cx| code.select_file("other.rs".into(), cx));
    assert_eq!(opened.banner(cx), None);
    opened.stop_workers(cx);
}
