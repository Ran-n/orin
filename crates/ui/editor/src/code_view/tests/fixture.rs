// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/25 16:28:21.521935
//+ Revised: 	2026/11/26 21:40:56.478354
// -----------------------------------------------------------------------------

//! A code view showing `main.rs` of a real folder, for the tests of what happens on disk.

use crate::{
    code_view::{Answer, CodeView, tests::code_view},
    editor::TextEditor,
    project_errors::project_error_message,
    shared::Shared,
};
use gpui::{Entity, TestAppContext};
use orin_process::background::Workers;
use orin_project::{FileContent, Project, ProjectError};
use std::{fs, io::ErrorKind, path::Path};
use tempfile::TempDir;

/// A project folder with its `main.rs` open in a code view.
pub(super) struct Opened {
    pub(super) folder: TempDir,
    pub(super) code: Entity<CodeView>,
    pub(super) shared: Entity<Shared>,
}

impl Opened {
    /// `main.rs` as it is on disk after `text` is written to it.
    pub(super) fn written(&self, text: &str) -> FileContent {
        fs::write(self.folder.path().join("main.rs"), text).unwrap();
        let project = Project::open(self.folder.path()).unwrap();
        project.read_file(Path::new("main.rs")).unwrap()
    }

    /// The answer to a check of the file.
    pub(super) fn observe(
        &self,
        result: Result<FileContent, ProjectError>,
        cx: &mut TestAppContext,
    ) {
        self.code
            .update(cx, |code, cx| code.observed_file(result, cx));
    }

    pub(super) fn banner(&self, cx: &mut TestAppContext) -> Option<String> {
        self.shared.read_with(cx, |shared, _| shared.error.clone())
    }

    pub(super) fn dismiss(&self, cx: &mut TestAppContext) {
        self.shared.update(cx, |shared, cx| shared.clear_error(cx));
    }

    pub(super) fn answer(&self, cx: &mut TestAppContext) -> Answer {
        self.code.read_with(cx, |code, _| code.answer)
    }

    pub(super) fn start_workers(&self, cx: &mut TestAppContext) {
        self.shared.update(cx, |shared, _| {
            shared.workers = Some(Workers::new(1, 4).unwrap());
        });
    }

    pub(super) fn stop_workers(&self, cx: &mut TestAppContext) {
        self.shared
            .update(cx, |shared, _| drop(shared.workers.take()));
    }
}

/// The open file with an edit in its editor.
pub(super) fn edit(opened: &Opened, cx: &mut TestAppContext) -> Entity<TextEditor> {
    let editor = opened.code.read_with(cx, |code, _| code.editor.clone());
    let editor = editor.expect("the open file's editor");
    editor.update(cx, |editor, cx| editor.replace(0..6, "edited", cx));
    editor
}

/// `main.rs` chosen in a folder, with no workers to read it and no banner about that.
pub(super) fn chosen(cx: &mut TestAppContext) -> Opened {
    let folder = tempfile::tempdir().unwrap();
    fs::write(folder.path().join("main.rs"), "before").unwrap();
    let project = Project::open(folder.path()).unwrap();
    let (code, model, shared) = code_view(cx);
    model.update(cx, |model, _| model.project = Some(project));
    code.update(cx, |code, cx| code.select_file("main.rs".into(), cx));
    let opened = Opened {
        folder,
        code,
        shared,
    };
    opened.dismiss(cx);
    opened
}

/// `main.rs` open, holding `text`.
pub(super) fn opened(cx: &mut TestAppContext, text: &str) -> Opened {
    let opened = chosen(cx);
    let file = opened.written(text);
    opened
        .code
        .update(cx, |code, cx| code.file_loaded(Ok(file), cx));
    opened
}

pub(super) fn missing() -> ProjectError {
    ProjectError::Io {
        path: "main.rs".into(),
        source: ErrorKind::NotFound.into(),
    }
}

pub(super) fn message() -> String {
    project_error_message(&missing()).to_owned()
}
