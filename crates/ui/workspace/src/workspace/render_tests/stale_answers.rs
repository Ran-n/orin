// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/26 22:40:10.424583
//+ Revised: 	2026/11/26 22:50:39.494835
// -----------------------------------------------------------------------------

//! Answers the window turns away because what asked for them is over: each counts against the
//! file shown (reads, diffs) or the document in its editor (saves, checks).

use super::{
    folder::{edit_file, folder, open_folder, start_workers},
    open,
};
use crate::{events::Event, shared::SharedAccess, workspace::Workspace};
use gpui::{Entity, TestAppContext, VisualTestContext};
use orin_project::{FileContent, ProjectError};
use orin_settings::{ViewerMode, WorkspaceSettings};
use std::path::{Path, PathBuf};
use tempfile::TempDir;

/// A window with `a.rs` open and edited in the first group.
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

fn apply(view: &Entity<Workspace>, event: Event, cx: &mut VisualTestContext) {
    cx.update(|window, cx| {
        view.update(cx, |workspace, cx| workspace.apply_event(event, window, cx))
    });
}

fn error(view: &Entity<Workspace>, cx: &mut VisualTestContext) -> Option<String> {
    view.read_with(cx, |workspace, cx| workspace.error(cx).map(str::to_owned))
}

/// `a.rs` as it is on disk.
fn on_disk(view: &Entity<Workspace>, cx: &mut VisualTestContext) -> FileContent {
    view.read_with(cx, |workspace, cx| {
        let project = workspace.project_model.read(cx).project.clone();
        let project = project.expect("a folder is open");
        project.read_file(Path::new("a.rs")).expect("a.rs reads")
    })
}

#[gpui::test]
fn regression_a_diff_still_on_its_way_is_turned_away_once_the_editor_is_back(
    cx: &mut TestAppContext,
) {
    // Its failure was said in the banner over the editor shown again.
    let (view, cx, _folders) = edited(cx);
    start_workers(&view, cx);
    let code = view.read_with(cx, |workspace, _| workspace.code_view_for(0).clone());
    code.update(cx, |code, cx| {
        code.set_viewer_mode(ViewerMode::Unstaged, cx)
    });
    let generation = code.read_with(cx, |code, _| code.showing.file_generation);
    code.update(cx, |code, cx| code.set_viewer_mode(ViewerMode::File, cx));
    assert_eq!(error(&view, cx), None);
    let group = 0;
    let result = Err(ProjectError::Binary);
    apply(
        &view,
        Event::Diff {
            generation,
            group,
            result,
        },
        cx,
    );
    assert_eq!(error(&view, cx), None);
}

/// A save on its way in the first group, whose file and document counts differ: (file, document).
fn counts_apart(view: &Entity<Workspace>, cx: &mut VisualTestContext) -> (u64, u64) {
    let code = view.read_with(cx, |workspace, _| workspace.code_view_for(0).clone());
    code.update(cx, |code, cx| {
        code.showing.file_generation = code.showing.document_generation + 10;
        let editor = code.editor.clone().expect("the editor");
        editor.update(cx, |editor, _| editor.saving = true);
        let showing = &code.showing;
        (showing.file_generation, showing.document_generation)
    })
}

/// The first group's save is still on its way.
fn saving(view: &Entity<Workspace>, cx: &mut VisualTestContext) -> bool {
    view.read_with(cx, |workspace, cx| {
        let code = workspace.code_view_for(0).read(cx);
        let editor = code.editor.as_ref();
        editor.is_some_and(|editor| editor.read(cx).saving)
    })
}

/// The answer to a save of `a.rs` that counted `generation`.
fn saved(view: &Entity<Workspace>, generation: u64, cx: &mut VisualTestContext) {
    let result = Ok(on_disk(view, cx));
    apply(
        view,
        Event::FileSaved {
            generation,
            group: 0,
            result,
        },
        cx,
    );
}

#[gpui::test]
fn unit_a_save_counts_against_the_document_and_a_read_against_the_file(cx: &mut TestAppContext) {
    let (view, cx, _folders) = edited(cx);
    let (file, document) = counts_apart(&view, cx);
    saved(&view, file, cx);
    assert!(
        saving(&view, cx),
        "a save is answered by the document's count"
    );
    saved(&view, document, cx);
    assert!(!saving(&view, cx));
    let result = Err(ProjectError::Binary);
    apply(
        &view,
        Event::File {
            generation: file,
            group: 0,
            result,
        },
        cx,
    );
    assert!(
        error(&view, cx).is_some(),
        "a read is answered by the file's count"
    );
}
