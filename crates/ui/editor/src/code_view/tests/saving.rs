// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/26 22:30:44.211110
//+ Revised: 	2026/11/27 02:58:40.372749
// -----------------------------------------------------------------------------

//! A save and the reads around it: what was read of the file before the save ended is old, and
//! never replaces the text the save wrote.

use super::fixture::{edit, opened};
use gpui::TestAppContext;

#[gpui::test]
fn regression_a_reload_still_on_its_way_when_a_save_starts_is_turned_away(cx: &mut TestAppContext) {
    // Its answer, read before the save wrote, took the editor back to the text before the save
    // and marked it clean, so the next save wrote that over the saved edits.
    let opened = opened(cx, "before");
    edit(&opened, cx);
    opened.start_workers(cx);
    let before = opened.code.update(cx, |code, cx| {
        code.showing.reloading = true;
        let before = code.showing.file_generation;
        code.save_editor(cx);
        before
    });
    opened.stop_workers(cx);
    opened.code.read_with(cx, |code, _| {
        assert_ne!(
            code.showing.file_generation, before,
            "an answer to come is to an older read"
        );
        assert!(!code.showing.reloading);
    });
}

#[gpui::test]
fn regression_a_check_begun_before_a_save_ended_is_turned_away(cx: &mut TestAppContext) {
    // It could have read the file before the save wrote it, and took the editor back to that.
    let opened = opened(cx, "before");
    edit(&opened, cx);
    let before = opened
        .code
        .read_with(cx, |code, _| code.showing.document_generation);
    let saved = opened.written("edited");
    opened
        .code
        .update(cx, |code, cx| code.file_saved(Ok(saved), cx));
    let after = opened
        .code
        .read_with(cx, |code, _| code.showing.document_generation);
    assert_ne!(before, after);
}

#[test]
fn regression_a_save_that_fails_after_the_window_closed_is_logged() {
    // The failure was dropped with a debug line, and nothing said the edit wasn't saved.
    let (sender, receiver) = crate::events::channel();
    drop(receiver);
    let failed = crate::events::Event::FileSaved {
        generation: 1,
        group: 0,
        result: Err(orin_project::ProjectError::Io {
            path: "a.rs".into(),
            source: std::io::Error::other("the disk is full"),
        }),
    };
    let log =
        orin_process::testing::logged(|| crate::code_view::file_io::send_save(&sender, failed));
    assert!(
        log.contains("ERROR") && log.contains("the disk is full"),
        "{log}"
    );
}
