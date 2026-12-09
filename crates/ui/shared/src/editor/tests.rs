// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/11 17:50:02.412850
//+ Revised: 	2026/11/29 23:28:02.926470
// -----------------------------------------------------------------------------

//! Headless native-widget contracts; OS pixels remain covered by rendered tests.

use super::{EditorAction, TextEditor};

use gpui::{
    Context, Entity, EntityInputHandler, Modifiers, MouseButton, TestAppContext, VisualTestContext,
    Window, point, px,
};
use orin_project::{MAX_FILE_BYTES, Project};
use std::{cell::RefCell, fs, path::Path, rc::Rc};
use tempfile::TempDir;

mod commands;
mod files;
mod find;
mod find_keys;
mod goal_column;
mod highlighting;
mod images;
mod input_method;
mod line_breaks;
mod long_lines;
mod masked;
mod measuring;
mod modifiers;
mod place;
mod reload;
mod row_keys;
mod scrolling;
mod selection;
mod tab_key;
mod typing;
mod wrapping;

fn prompt(cx: &mut TestAppContext) -> (Entity<TextEditor>, &mut VisualTestContext) {
    let (editor, cx) =
        cx.add_window_view(|_, cx| TextEditor::prompt("test-prompt", Default::default(), cx));
    update(&editor, cx, |view, window, _| window.focus(&view.focus));
    cx.run_until_parked();
    (editor, cx)
}

fn update<R>(
    editor: &Entity<TextEditor>,
    cx: &mut VisualTestContext,
    action: impl FnOnce(&mut TextEditor, &mut Window, &mut Context<TextEditor>) -> R,
) -> R {
    cx.update(|window, cx| editor.update(cx, |view, cx| action(view, window, cx)))
}

fn file_editor<'a>(
    cx: &'a mut TestAppContext,
    text: &str,
) -> (
    TempDir,
    Project,
    Entity<TextEditor>,
    &'a mut VisualTestContext,
) {
    let directory = TempDir::new().unwrap();
    fs::write(directory.path().join("file.rs"), text).unwrap();
    let project = Project::open(directory.path()).unwrap();
    let file = project.read_file(Path::new("file.rs")).unwrap();
    let (editor, cx) = cx.add_window_view(|_, cx| TextEditor::file(file, Default::default(), cx));
    update(&editor, cx, |view, window, _| window.focus(&view.focus));
    cx.run_until_parked();
    (directory, project, editor, cx)
}
