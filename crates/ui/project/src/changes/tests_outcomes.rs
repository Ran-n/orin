// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/24 05:00:34.018032
//+ Revised: 	2026/11/26 19:08:25.349668
// -----------------------------------------------------------------------------

//! The Changes tab's outcomes as a component: the errors said in plain words, an unreadable Git,
//! the count badge, and a closed session's forgotten choice.

use super::tests::{agent, changed, view};
use crate::project_model::GitAnswer;
use gpui::TestAppContext;
use orin_project::ProjectError;
use std::path::PathBuf;

#[gpui::test]
fn regression_errors_are_said_in_plain_words(cx: &mut TestAppContext) {
    let view = view(cx);
    view.update(cx, |view, cx| {
        let failure = || ProjectError::Git("fatal: bad object HEAD".into());
        view.stats_loaded(Err(failure()), cx);
        assert!(!view.error.as_deref().unwrap().contains("fatal"));
        view.diff_loaded(Err(failure()), cx);
        assert!(!view.error.as_deref().unwrap().contains("fatal"));
    });
}

#[gpui::test]
fn regression_an_unreadable_git_is_said_not_taken_for_no_repository(cx: &mut TestAppContext) {
    // Git's failed status made the tab claim the project was not a repository and show whole files.
    let view = view(cx);
    let model = view.read_with(cx, |view, _| view.project.clone());
    model.update(cx, |model, _| model.git_answer = GitAnswer::Failed);
    let id = view.entity_id();
    view.update(cx, |view, cx| {
        view.set_agent(Some(agent(id, &["a.rs"])), cx);
        assert!(!view.is_git());
        let error = view.error.clone().unwrap_or_default();
        assert!(error.contains("Git couldn't be read"), "{error}");
        assert!(view.diff_text.is_empty() && view.files.is_empty());
    });
}

#[gpui::test]
fn regression_a_git_read_no_worker_took_is_not_called_unreadable(cx: &mut TestAppContext) {
    let view = view(cx);
    let model = view.read_with(cx, |view, _| view.project.clone());
    model.update(cx, |model, _| model.git_answer = GitAnswer::Refused);
    let id = view.entity_id();
    view.update(cx, |view, cx| {
        view.set_agent(Some(agent(id, &["a.rs"])), cx);
        let error = view.error.clone().unwrap_or_default();
        assert!(error.contains("Refresh the project"), "{error}");
        assert!(!error.contains("Git couldn't be read"), "{error}");
    });
}

#[gpui::test]
fn regression_the_badge_counts_the_files_inside_the_project(cx: &mut TestAppContext) {
    // It counted the reported files, so one outside the project made the badge larger than the list.
    let view = view(cx);
    let session = view.entity_id();
    view.update(cx, |view, cx| {
        view.set_agent(Some(agent(session, &["a.rs", "../outside.rs"])), cx);
        assert_eq!(view.count(cx), 2, "before the files are counted");
        view.stats_loaded(Ok(vec![changed("a.rs")]), cx);
        assert_eq!(view.count(cx), 1);
    });
}

#[gpui::test]
fn regression_a_closed_sessions_choice_is_forgotten(cx: &mut TestAppContext) {
    let view = view(cx);
    let session = view.entity_id();
    view.update(cx, |view, _| {
        view.chosen.insert(session, PathBuf::from("a.rs"));
        view.forget_session(session);
        assert!(view.chosen.is_empty());
    });
}
