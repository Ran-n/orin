// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/24 11:25:49.185744
//+ Revised: 	2026/11/24 11:25:49.185744
// -----------------------------------------------------------------------------

//! Where files were scrolled, across tabs: each comes back to its own place, and what the settings
//! remember of it follows the view.

use super::{
    draw,
    tab_keys::{NEXT, PREVIOUS, press, three_tabs, with_tabs},
};
use crate::{shared::SharedAccess, workspace::Workspace};
use gpui::{Entity, TestAppContext, VisualTestContext, point, px};
use orin_settings::WorkspaceSettings;
use std::path::{Path, PathBuf};
use tempfile::TempDir;

/// Far more lines than the window shows.
const ROWS: usize = 400;

/// The window with `settings`, where every file of the folder is long.
fn long_files(
    settings: WorkspaceSettings,
    cx: &mut TestAppContext,
) -> (Entity<Workspace>, &mut VisualTestContext, [TempDir; 2]) {
    let (view, cx, folders) = with_tabs(settings, cx);
    for file in ["a.rs", "b.md", "c.rs"] {
        std::fs::write(folders[1].path().join(file), "text\n".repeat(ROWS)).expect("written");
    }
    file_arrives(&view, cx);
    (view, cx, folders)
}

/// The read of the open file arrives, and it is drawn.
fn file_arrives(view: &Entity<Workspace>, cx: &mut VisualTestContext) {
    view.update(cx, |workspace, cx| {
        let path = workspace.settings(cx).document_file(0).cloned();
        let path = path.expect("a file is open");
        let project = workspace.project_model.read(cx).project.clone();
        let file = project.expect("a folder is open").read_file(&path);
        let code = workspace.code_view_for(0).clone();
        code.update(cx, |code, cx| code.file_loaded(file, cx));
    });
    draw(view, 1440., cx);
    cx.run_until_parked();
    draw(view, 1440., cx);
}

/// Scroll the open file's editor down by `distance`, as the wheel does.
fn scroll(view: &Entity<Workspace>, distance: f32, cx: &mut VisualTestContext) {
    view.update(cx, |workspace, cx| {
        let editor = workspace.code_view_for(0).read(cx).editor.clone();
        editor.expect("the editor").update(cx, |editor, cx| {
            editor.scroll.set_offset(point(px(0.), px(-distance)));
            cx.notify();
        });
    });
    draw(view, 1440., cx);
    cx.run_until_parked();
}

fn first_line(view: &Entity<Workspace>, cx: &mut VisualTestContext) -> Option<usize> {
    view.read_with(cx, |workspace, cx| {
        let editor = workspace.code_view_for(0).read(cx).editor.clone();
        editor.expect("the editor").read(cx).first_visible_line()
    })
}

fn remembered(view: &Entity<Workspace>, file: &str, cx: &mut VisualTestContext) -> Option<usize> {
    view.read_with(cx, |workspace, cx| {
        workspace.settings(cx).scroll_line(Path::new(file))
    })
}

#[gpui::test]
fn regression_a_long_file_fits_the_workbench_editor(cx: &mut TestAppContext) {
    // It was as tall as its text, so nothing scrolled.
    let (view, cx, _folders) = long_files(three_tabs(), cx);
    view.read_with(cx, |workspace, cx| {
        let editor = workspace.code_view_for(0).read(cx).editor.clone();
        let scroll = editor.expect("the editor").read(cx).scroll.clone();
        assert!(scroll.bounds().bottom() <= px(800.), "inside the window");
        assert!(scroll.max_offset().height > px(1_000.), "it scrolls");
    });
}

#[gpui::test]
fn component_each_tab_comes_back_to_where_it_was_scrolled(cx: &mut TestAppContext) {
    let (view, cx, _folders) = long_files(three_tabs(), cx);
    scroll(&view, 2_000., cx);
    let line = first_line(&view, cx).expect("drawn");
    assert!(line > 50, "{line}");
    assert_eq!(remembered(&view, "a.rs", cx), Some(line));
    press(NEXT, &view, cx);
    file_arrives(&view, cx);
    assert_eq!(first_line(&view, cx), Some(0), "another file");
    press(PREVIOUS, &view, cx);
    file_arrives(&view, cx);
    assert_eq!(first_line(&view, cx), Some(line));
    assert_eq!(remembered(&view, "a.rs", cx), Some(line), "kept meanwhile");
}

#[gpui::test]
fn component_a_restart_shows_the_file_where_it_was(cx: &mut TestAppContext) {
    let mut settings = three_tabs();
    settings.editor_cursor = 1_500;
    settings.remember_scroll(Path::new("a.rs"), 120);
    let (view, cx, _folders) = long_files(settings, cx);
    assert_eq!(first_line(&view, cx), Some(120), "not where the caret is");
}

#[gpui::test]
fn component_going_to_a_line_wins_over_the_remembered_place(cx: &mut TestAppContext) {
    let mut settings = three_tabs();
    settings.remember_scroll(Path::new("a.rs"), 120);
    let (view, cx, _folders) = long_files(settings, cx);
    view.update(cx, |workspace, cx| {
        let editor = workspace.code_view_for(0).read(cx).editor.clone();
        let editor = editor.expect("the editor");
        editor.update(cx, |editor, cx| editor.select(10..10, cx));
    });
    draw(&view, 1440., cx);
    cx.run_until_parked();
    assert_eq!(first_line(&view, cx), Some(2), "the caret's line");
}

#[gpui::test]
fn component_another_folder_forgets_the_places(cx: &mut TestAppContext) {
    let mut settings = three_tabs();
    settings.remember_scroll(Path::new("a.rs"), 120);
    let (view, cx, _folders) = long_files(settings, cx);
    view.update(cx, |workspace, cx| drop(workspace.detach_project(cx)));
    assert_eq!(remembered(&view, "a.rs", cx), None);
}

#[gpui::test]
fn component_a_file_that_is_not_drawn_keeps_its_place(cx: &mut TestAppContext) {
    let mut settings = three_tabs();
    settings.selected_file = Some(PathBuf::from("b.md"));
    settings.markdown_preview = true;
    settings.remember_scroll(Path::new("b.md"), 120);
    let (view, cx, _folders) = long_files(settings, cx);
    assert_eq!(first_line(&view, cx), None, "behind its preview");
    assert_eq!(remembered(&view, "b.md", cx), Some(120));
}
