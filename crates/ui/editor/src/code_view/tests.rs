// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 12:23:28.769150
//+ Revised: 	2026/11/26 22:30:44.459928
// -----------------------------------------------------------------------------

//! The Code view as a component: choosing and closing files, the preview, and what loads.

mod banners;
mod conflicts;
mod disk;
mod edit_refusals;
mod fixture;
mod links;
mod refreshing;
mod refused;
mod reload_refused;
mod saving;
mod unreadable;

use super::{Answer, CodeView};
use crate::{
    code_layout::NO_CHANGES,
    code_view::Follow,
    diff_view::LineKind,
    project_model::ProjectModel,
    shared::{Shared, SharedAccess},
};
use gpui::{AppContext, Entity, TestAppContext};
use orin_process::background::Workers;
use orin_project::{Project, ProjectError};
use orin_settings::{ReviewTab, ViewerMode, WorkspaceSettings};
use std::path::{Path, PathBuf};

pub(crate) fn code_view(
    cx: &mut TestAppContext,
) -> (Entity<CodeView>, Entity<ProjectModel>, Entity<Shared>) {
    let shared = cx.new(|_| Shared::new(WorkspaceSettings::default(), None));
    let (sender, _receiver) = crate::events::channel();
    let model = cx.new(|_| ProjectModel::new(shared.clone(), sender.clone()));
    let parts = (shared.clone(), Default::default(), sender);
    let code = cx.new(|cx| CodeView::new(parts, model.clone(), cx));
    (code, model, shared)
}

#[gpui::test]
fn component_choosing_a_file_shows_the_documents_and_leaves_the_review(cx: &mut TestAppContext) {
    let (code, _, shared) = code_view(cx);
    shared.update(cx, |shared, _| {
        let pane = &mut shared.settings.layout.supervisor.pane;
        pane.review.visible = false;
        pane.documents.visible = false;
        pane.review_tab = ReviewTab::Changes;
        shared.settings.viewer_mode = ViewerMode::Staged;
    });
    code.update(cx, |code, cx| {
        code.select_file(PathBuf::from("notes.md"), cx)
    });
    shared.read_with(cx, |shared, _| {
        let settings = &shared.settings;
        assert_eq!(settings.selected_file, Some(PathBuf::from("notes.md")));
        assert_eq!(settings.viewer_mode, ViewerMode::File);
        let pane = settings.layout.supervisor.pane;
        assert!(pane.documents.visible && !pane.review.visible);
        assert_eq!(pane.review_tab, ReviewTab::Changes);
        assert!(shared.dirty.is_some());
    });
    code.read_with(cx, |code, cx| {
        assert!(code.can_preview_markdown(cx));
        assert!(code.content.is_empty(), "nothing to read without a project");
    });
}

#[gpui::test]
fn component_closing_the_file_forgets_answers_still_on_their_way(cx: &mut TestAppContext) {
    let (code, _, shared) = code_view(cx);
    shared.update(cx, |shared, _| {
        shared.settings.selected_file = Some(PathBuf::from("main.rs"))
    });
    code.update(cx, |code, cx| {
        let (file, document) = (
            code.showing.file_generation,
            code.showing.document_generation,
        );
        code.close_file(cx);
        assert!(code.showing.file_generation > file);
        assert!(code.showing.document_generation > document);
    });
    shared.read_with(cx, |shared, _| {
        assert!(shared.settings.selected_file.is_none())
    });
}

#[gpui::test]
fn component_a_diff_view_is_never_previewed(cx: &mut TestAppContext) {
    let (code, _, shared) = code_view(cx);
    shared.update(cx, |shared, _| {
        shared.settings.selected_file = Some(PathBuf::from("README.md"));
        shared.settings.markdown_preview = true;
    });
    code.update(cx, |code, cx| {
        assert!(code.previewing_markdown(cx));
        code.set_viewer_mode(ViewerMode::Unstaged, cx);
        assert!(!code.previewing_markdown(cx));
        code.toggle_markdown_preview(cx);
    });
    shared.read_with(cx, |shared, _| {
        assert!(shared.settings.markdown_preview, "unchanged")
    });
}

#[gpui::test]
fn component_an_empty_diff_says_there_are_no_changes(cx: &mut TestAppContext) {
    let (code, _, _) = code_view(cx);
    code.update(cx, |code, cx| {
        code.diff_loaded(Ok(String::new()), cx);
        assert_eq!(&*code.content, NO_CHANGES);
    });
}

#[gpui::test]
fn regression_only_a_diff_is_drawn_as_one(cx: &mut TestAppContext) {
    // Any text shown in place of the editor was: a reason starting with `-` read as removed.
    let (code, _, _) = code_view(cx);
    let mut kinds = |answer| {
        code.update(cx, |code, _| {
            code.set_content("- one\n+ two\n", answer);
            let lines = code.diff.lines().iter();
            lines.map(|line| line.kind).collect::<Vec<_>>()
        })
    };
    for answer in [Answer::Awaited, Answer::NoChanges, Answer::Failed] {
        let plain = [LineKind::Context, LineKind::Context];
        assert_eq!(kinds(answer), plain, "{answer:?}");
    }
    assert_eq!(kinds(Answer::Arrived), [LineKind::Removed, LineKind::Added]);
}

#[gpui::test]
fn component_a_file_that_cannot_be_shown_says_why(cx: &mut TestAppContext) {
    let (code, _, shared) = code_view(cx);
    code.update(cx, |code, cx| {
        code.file_loaded(Err(ProjectError::Binary), cx);
        assert!(code.editor.is_none());
        // "Loading…" used to stay in the view for good.
        assert_eq!(code.answer, Answer::Failed);
        assert!(code.content.contains("binary file"), "{}", code.content);
    });
    shared.read_with(cx, |shared, _| {
        let error = shared.error.as_deref().unwrap_or_default();
        assert!(error.contains("binary file"), "{error}");
    });
    code.update(cx, |code, cx| {
        code.diff_loaded(Err(ProjectError::Git("failure under test".into())), cx);
        assert_eq!(code.answer, Answer::Failed);
        assert!(code.content.contains("Git diff"), "{}", code.content);
    });
}

/// A project folder with `main.rs` open in the view, edited but not saved.
fn editing(cx: &mut TestAppContext) -> (tempfile::TempDir, Entity<CodeView>, Entity<Shared>) {
    let folder = tempfile::tempdir().unwrap();
    std::fs::write(folder.path().join("main.rs"), "before").unwrap();
    let project = Project::open(folder.path()).unwrap();
    let file = project.read_file(Path::new("main.rs")).unwrap();
    let (code, model, shared) = code_view(cx);
    model.update(cx, |model, _| model.project = Some(project));
    shared.update(cx, |shared, _| {
        shared.workers = Some(Workers::new(1, 4).unwrap())
    });
    code.update(cx, |code, cx| {
        code.select_file("main.rs".into(), cx);
        code.file_loaded(Ok(file), cx);
        let editor = code.editor.clone().unwrap();
        editor.update(cx, |editor, cx| editor.replace(0..6, "edited", cx));
        assert!(code.editor_busy(cx));
    });
    shared.update(cx, |shared, _| drop(shared.workers.take()));
    (folder, code, shared)
}

fn edited_text(code: &CodeView, cx: &gpui::App) -> Option<String> {
    let editor = code.editor.as_ref()?;
    Some(editor.read(cx).buffer().text().to_owned())
}

#[gpui::test]
fn regression_unsaved_edits_survive_a_look_at_the_diff(cx: &mut TestAppContext) {
    // Back on the file, the view still counted as showing the diff, so the next check for a
    // changed document read the file again and dropped the edits.
    let (_folder, code, _) = editing(cx);
    code.update(cx, |code, cx| {
        code.set_viewer_mode(ViewerMode::Unstaged, cx);
        code.set_viewer_mode(ViewerMode::File, cx);
        assert_eq!(
            code.showing.shown,
            Some(("main.rs".into(), ViewerMode::File))
        );
        assert_eq!(code.show_document_if_changed(cx), Follow::Followed);
        assert_eq!(edited_text(code, cx).as_deref(), Some("edited"));
    });
}

#[gpui::test]
fn regression_a_document_never_replaces_unsaved_edits(cx: &mut TestAppContext) {
    // Closing the other group's last tab moved its document here over the edits.
    let (_folder, code, shared) = editing(cx);
    for wanted in [Some(PathBuf::from("other.rs")), None] {
        shared.update(cx, |shared, _| shared.settings.selected_file = wanted);
        code.update(cx, |code, cx| {
            assert_eq!(code.show_document_if_changed(cx), Follow::HeldByEdits);
            assert_eq!(code.show_document(cx), Follow::HeldByEdits);
            assert_eq!(edited_text(code, cx).as_deref(), Some("edited"));
        });
    }
    shared.read_with(cx, |shared, _| {
        let error = shared.error.as_deref().unwrap_or_default();
        assert!(error.contains("Save the edited file"), "{error}");
    });
}

#[gpui::test]
fn regression_a_failed_save_says_it_was_not_saved(cx: &mut TestAppContext) {
    let (_folder, code, shared) = editing(cx);
    code.update(cx, |code, cx| {
        code.file_saved(Err(ProjectError::TooLarge), cx);
        assert_eq!(edited_text(code, cx).as_deref(), Some("edited"));
    });
    shared.read_with(cx, |shared, _| {
        let error = shared.error.as_deref().unwrap_or_default();
        assert!(error.contains("not saved"), "{error}");
    });
}

#[gpui::test]
fn regression_a_save_that_succeeds_takes_back_the_failure_before_it(cx: &mut TestAppContext) {
    let (folder, code, shared) = editing(cx);
    let failure = || ProjectError::Io {
        path: "main.rs".into(),
        source: std::io::ErrorKind::PermissionDenied.into(),
    };
    let saved = || {
        let project = Project::open(folder.path()).unwrap();
        std::fs::write(folder.path().join("main.rs"), "edited").unwrap();
        Ok(project.read_file(Path::new("main.rs")).unwrap())
    };
    code.update(cx, |code, cx| {
        code.file_saved(Err(failure()), cx);
        assert!(code.error(cx).is_some());
        code.file_saved(saved(), cx);
    });
    shared.read_with(cx, |shared, _| assert_eq!(shared.error, None));
    code.update(cx, |code, cx| {
        code.file_saved(Err(failure()), cx);
        code.fail("Something else", cx);
        code.file_saved(saved(), cx);
    });
    shared.read_with(cx, |shared, _| {
        assert_eq!(shared.error.as_deref(), Some("Something else"), "kept");
    });
}

#[gpui::test]
fn regression_a_failed_save_keeps_the_conflict_found_before_it(cx: &mut TestAppContext) {
    let (_folder, code, _shared) = editing(cx);
    code.update(cx, |code, cx| {
        code.file_saved(Err(ProjectError::Conflict), cx);
        code.file_saved(Err(ProjectError::TooLarge), cx);
        let editor = code.editor.clone().unwrap();
        assert!(editor.read(cx).disk.conflict());
    });
}

#[test]
fn unit_a_read_that_panics_is_answered_with_an_error() {
    let result: Result<(), _> =
        crate::project_errors::answered("read", Path::new("main.rs"), || {
            panic!("failure under test")
        });
    assert!(matches!(result, Err(ProjectError::Io { path, .. }) if path == Path::new("main.rs")));
}

#[gpui::test]
fn regression_choosing_the_open_file_again_keeps_its_editor(cx: &mut TestAppContext) {
    // It was read again, which lost the cursor and undo, and refused under unsaved edits.
    let (_folder, code, shared) = editing(cx);
    code.update(cx, |code, cx| {
        code.set_viewer_mode(ViewerMode::Unstaged, cx);
        let editor = code.editor.clone();
        shared.update(cx, |shared, cx| shared.clear_error(cx));
        code.select_file("main.rs".into(), cx);
        assert_eq!(code.editor, editor);
        assert_eq!(edited_text(code, cx).as_deref(), Some("edited"));
        assert_eq!(code.viewer_mode(cx), ViewerMode::File);
    });
    shared.read_with(cx, |shared, _| assert_eq!(shared.error, None));
}
