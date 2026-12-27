/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 04:12:08.208687
+ Revised: 	2026/12/27 04:12:08.208687
*/

//! What Source Control says when it lists nothing, and why.

use super::{no_git_hint, texts};
use crate::{
    project_model::{GitAnswer, ProjectModel},
    shared::Shared,
};
use gpui::{AppContext, TestAppContext};
use orin_project::Project;
use orin_settings::WorkspaceSettings;

#[gpui::test]
fn regression_source_control_says_why_it_lists_nothing(cx: &mut TestAppContext) {
    let folder = tempfile::tempdir().expect("a temporary folder");
    let shared = cx.new(|_| Shared::new(WorkspaceSettings::default(), None));
    let (sender, _receiver) = crate::events::channel();
    let model = cx.new(|_| ProjectModel::new(shared, sender));
    model.update(cx, |model, _| {
        assert_eq!(no_git_hint(model), texts::no_folder());
        model.loading = true;
        assert_eq!(no_git_hint(model), texts::opening());
        model.loading = false;
        model.project = Some(Project::open(folder.path()).expect("the folder opens"));
        assert_eq!(no_git_hint(model), texts::reading());
        model.git_answer = GitAnswer::Arrived;
        assert_eq!(no_git_hint(model), texts::not_git());
        model.git_answer = GitAnswer::Failed;
        assert_eq!(no_git_hint(model), texts::failed());
        // A read no worker took isn't Git that failed.
        model.git_answer = GitAnswer::Refused;
        assert_eq!(no_git_hint(model), texts::refused());
    });
}
