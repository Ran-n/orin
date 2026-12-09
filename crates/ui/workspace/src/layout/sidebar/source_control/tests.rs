//! What Source Control says when it lists nothing, and why.

use super::{GIT_FAILED, GIT_REFUSED, NO_FOLDER, NOT_GIT, OPENING, READING, no_git_hint};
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
        assert_eq!(no_git_hint(model), NO_FOLDER);
        model.loading = true;
        assert_eq!(no_git_hint(model), OPENING);
        model.loading = false;
        model.project = Some(Project::open(folder.path()).expect("the folder opens"));
        assert_eq!(no_git_hint(model), READING);
        model.git_answer = GitAnswer::Arrived;
        assert_eq!(no_git_hint(model), NOT_GIT);
        model.git_answer = GitAnswer::Failed;
        assert_eq!(no_git_hint(model), GIT_FAILED);
        // A read no worker took isn't Git that failed.
        model.git_answer = GitAnswer::Refused;
        assert_eq!(no_git_hint(model), GIT_REFUSED);
    });
}
