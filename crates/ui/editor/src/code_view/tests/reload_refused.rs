// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/26 20:06:55.489677
//+ Revised: 	2026/11/26 22:18:26.237119
// -----------------------------------------------------------------------------

//! Reloads from disk the workspace was too busy to start: what the banner says, and when it goes.

use super::fixture::opened;
use crate::shared::SharedAccess;
use gpui::TestAppContext;
use orin_project::Project;
use std::{
    path::Path,
    time::{Duration, SystemTime},
};

#[gpui::test]
fn regression_a_refused_reload_leaves_the_warning_it_would_settle(cx: &mut TestAppContext) {
    // The warning was cleared before the reload was known to start, and a refusal took its place.
    let opened = opened(cx, "before");
    opened.code.update(cx, |code, cx| {
        code.fail("main.rs changed on disk.", cx);
        code.reload_editor(cx);
        assert_eq!(code.error(cx), Some("main.rs changed on disk."));
    });
}

#[gpui::test]
fn regression_a_refused_reload_is_not_said_once_the_folder_closes(cx: &mut TestAppContext) {
    let opened = opened(cx, "before");
    opened.code.update(cx, |code, cx| {
        code.reload_editor(cx);
        assert!(code.error(cx).is_some(), "the refusal is said");
        code.forget(cx);
        assert_eq!(code.error(cx), None);
    });
}

#[gpui::test]
fn regression_a_refused_reload_of_a_file_not_in_an_editor_leaves_the_banner(
    cx: &mut TestAppContext,
) {
    // The banner was cleared before the read was known to start.
    let opened = opened(cx, "before");
    opened.code.update(cx, |code, cx| {
        code.select_file("other.rs".into(), cx);
        assert!(code.editor.is_none(), "nothing read it");
        code.fail("other.rs couldn't be read.", cx);
        code.reload_editor(cx);
        assert_eq!(code.error(cx), Some("other.rs couldn't be read."));
    });
}

#[gpui::test]
fn regression_a_refused_reload_is_not_said_once_the_disk_text_is_taken(cx: &mut TestAppContext) {
    // It said to reload again after the editor had taken the file's new text by itself.
    let opened = opened(cx, "before");
    let file = opened.written("after");
    opened.code.update(cx, |code, cx| {
        code.reload_editor(cx);
        assert!(code.error(cx).is_some(), "the refusal is said");
        code.observed_file(Ok(file), cx);
        assert_eq!(code.error(cx), None);
    });
}

#[gpui::test]
fn regression_a_rewrite_under_unsaved_edits_keeps_the_refused_reload_said(cx: &mut TestAppContext) {
    // The same bytes written again cleared it, though the edits stayed and nothing was reloaded.
    let opened = opened(cx, "before");
    let path = opened.folder.path().join("main.rs");
    std::fs::write(&path, "before").unwrap();
    let later = SystemTime::now() + Duration::from_secs(10);
    let file = std::fs::File::options().write(true).open(&path).unwrap();
    file.set_modified(later).unwrap();
    drop(file);
    let rewritten = Project::open(opened.folder.path()).unwrap();
    let rewritten = rewritten.read_file(Path::new("main.rs")).unwrap();
    opened.code.update(cx, |code, cx| {
        let editor = code.editor.clone().expect("the open file's editor");
        editor.update(cx, |editor, cx| editor.replace(0..6, "edited", cx));
        code.reload_editor(cx);
        let said = code.error(cx).map(str::to_owned);
        assert!(said.is_some(), "the refusal is said");
        code.observed_file(Ok(rewritten), cx);
        assert_eq!(code.error(cx).map(str::to_owned), said);
    });
}

#[gpui::test]
fn regression_a_refused_reload_is_not_said_once_the_edits_are_saved(cx: &mut TestAppContext) {
    // Saved, the file matched the editor, but the banner still asked for a reload.
    let opened = opened(cx, "before");
    opened.code.update(cx, |code, cx| {
        let editor = code.editor.clone().expect("the open file's editor");
        editor.update(cx, |editor, cx| editor.replace(0..6, "edited", cx));
        code.reload_editor(cx);
        assert!(code.error(cx).is_some(), "the refusal is said");
    });
    let saved = opened.written("edited");
    opened.code.update(cx, |code, cx| {
        code.file_saved(Ok(saved), cx);
        assert_eq!(code.error(cx), None);
    });
}

#[gpui::test]
fn regression_a_refused_reload_is_not_said_once_the_file_is_found_unchanged(
    cx: &mut TestAppContext,
) {
    // The editor already held what is on disk; the banner still asked for a reload.
    let opened = opened(cx, "before");
    let file = opened.code.read_with(cx, |code, cx| {
        let editor = code
            .editor
            .as_ref()
            .expect("the open file's editor")
            .read(cx);
        editor.document().expect("its document").original().clone()
    });
    opened.code.update(cx, |code, cx| {
        code.reload_editor(cx);
        assert!(code.error(cx).is_some(), "the refusal is said");
        code.observed_file(Ok(file), cx);
        assert_eq!(code.error(cx), None);
    });
}

#[gpui::test]
fn regression_a_reload_from_a_diff_remembers_the_file_is_shown(cx: &mut TestAppContext) {
    // The view went back to the file without the settings being marked for saving.
    let opened = opened(cx, "before");
    opened.code.update(cx, |code, cx| {
        code.set_viewer_mode(orin_settings::ViewerMode::Unstaged, cx)
    });
    opened.shared.update(cx, |shared, _| shared.dirty = None);
    opened.code.update(cx, |code, cx| code.reload_editor(cx));
    assert!(
        opened
            .shared
            .read_with(cx, |shared, _| shared.dirty.is_some())
    );
}
