// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/24 06:40:48.251132
//+ Revised: 	2026/11/24 06:40:48.251132
// -----------------------------------------------------------------------------

//! Folder changes while the workers take no more jobs.

use super::open;
use crate::workspace::{FolderChange, WorkingAgents};
use gpui::TestAppContext;
use orin_settings::WorkspaceSettings;
use std::{path::PathBuf, sync::mpsc, thread, time::Duration};

#[gpui::test]
fn regression_a_refused_cleanup_runs_off_the_ui_thread(cx: &mut TestAppContext) {
    // The job was dropped here, which stopped the folder's sessions on the UI thread.
    let (view, cx, _store) = open(WorkspaceSettings::default(), cx);
    let (done, ran) = mpsc::channel();
    view.update(cx, |workspace, cx| {
        let cleanup = move || done.send(thread::current().id()).expect("the test listens");
        workspace.submit_cleanup(cleanup, cx);
    });
    let ran_on = ran.recv_timeout(Duration::from_secs(10)).expect("it ran");
    assert_ne!(ran_on, thread::current().id());
}

#[gpui::test]
fn regression_a_refused_folder_change_does_not_stop_agents_at_the_next(cx: &mut TestAppContext) {
    let (view, cx, _store) = open(WorkspaceSettings::default(), cx);
    view.update(cx, |workspace, cx| {
        let change = FolderChange::Open(PathBuf::from("elsewhere"));
        workspace.stop_agents_and_change(change, cx);
        assert_eq!(workspace.working_agents, WorkingAgents::Hold);
        assert!(!workspace.project_model.read(cx).loading);
    });
}
