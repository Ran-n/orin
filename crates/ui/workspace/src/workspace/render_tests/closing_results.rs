// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/27 02:29:55.769312
//+ Revised: 	2026/11/27 02:29:55.769312
// -----------------------------------------------------------------------------

//! Work that finishes after Orin began to quit: the final save has its copy of the settings and
//! the sessions are being stopped, so a folder opened or a settings file reread then is dropped.

use super::{
    folder::{folder, open_folder},
    open,
};
use crate::{
    shared::SharedAccess,
    workspace::{Workspace, saving::SettingsFile},
};
use gpui::{Entity, TestAppContext, VisualTestContext};
use orin_project::{Project, ProjectWatch};
use orin_settings::WorkspaceSettings;
use std::path::{Path, PathBuf};

fn quit(view: &Entity<Workspace>, cx: &mut VisualTestContext) {
    view.update(cx, |workspace, cx| {
        workspace
            .shared
            .update(cx, |shared, _| shared.closing = true)
    });
}

fn root(view: &Entity<Workspace>, cx: &mut VisualTestContext) -> Option<PathBuf> {
    view.read_with(cx, |workspace, cx| {
        workspace
            .project_model
            .read(cx)
            .root()
            .map(Path::to_path_buf)
    })
}

#[gpui::test]
fn regression_a_folder_that_opens_after_orin_quits_is_dropped(cx: &mut TestAppContext) {
    // Its arrival left the open folder, stopping its sessions a second time beside the quit.
    let (view, cx, _store) = open(WorkspaceSettings::default(), cx);
    let first = folder();
    open_folder(&view, first.path(), cx);
    let before = root(&view, cx);
    quit(&view, cx);
    let other = folder();
    let project = Project::open(other.path()).expect("the folder opens");
    let entries = project.list_dir(Path::new("")).expect("its files");
    let watch = ProjectWatch::new(project.root());
    view.update(cx, |workspace, cx| {
        workspace.project_loaded(Ok((project, entries, watch)), cx)
    });
    assert_eq!(root(&view, cx), before);
}

#[gpui::test]
fn regression_a_settings_file_reread_after_orin_quits_is_dropped(cx: &mut TestAppContext) {
    // It replaced the settings, bound its shortcuts and searched its tool folders as Orin closed.
    let (view, cx, _store) = open(WorkspaceSettings::default(), cx);
    view.update(cx, |workspace, _| {
        workspace.settings_file = SettingsFile::Unread
    });
    quit(&view, cx);
    let stored = WorkspaceSettings {
        tool_directories: vec![PathBuf::from("/tools/repaired")],
        ..WorkspaceSettings::default()
    };
    view.update(cx, |workspace, cx| {
        workspace.settings_reread(Ok(stored), cx)
    });
    view.read_with(cx, |workspace, cx| {
        assert_eq!(workspace.settings_file, SettingsFile::Unread);
        assert!(workspace.settings(cx).tool_directories.is_empty());
    });
}
