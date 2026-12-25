// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/26 19:08:23.860214
//+ Revised: 	2026/11/26 20:06:55.752460
// -----------------------------------------------------------------------------

//! Work the background queue refused, as the Changes tab tells it: a count or diff that couldn't
//! start, said in the panel, asked again, and taken back once it starts.

use super::{
    ChangesView,
    tests::{agent, changed, view},
};
use crate::project_model::{GitAnswer, Saving};
use gpui::{Entity, TestAppContext};
use orin_process::background::Workers;
use orin_project::Project;
use std::{
    path::Path,
    time::{Duration, Instant},
};

#[gpui::test]
fn regression_a_refused_count_is_said_and_retried(cx: &mut TestAppContext) {
    // "Loading…" stayed until something changed on disk.
    let folder = tempfile::tempdir().unwrap();
    let view = view(cx);
    let (model, shared) = view.read_with(cx, |view, _| (view.project.clone(), view.shared.clone()));
    model.update(cx, |model, _| {
        model.project = Some(Project::open(folder.path()).unwrap());
        model.git_answer = GitAnswer::Arrived;
    });
    let session = view.entity_id();
    view.update(cx, |view, cx| {
        view.set_agent(Some(agent(session, &["a.rs"])), cx);
        let error = view.error.clone().unwrap_or_default();
        assert!(error.contains("Refresh the project"), "{error}");
    });
    shared.update(cx, |shared, _| {
        shared.workers = Some(Workers::new(1, 4).expect("a worker starts"));
    });
    model.update(cx, |_, cx| cx.notify());
    cx.run_until_parked();
    view.read_with(cx, |view, _| {
        assert_eq!(view.error, None, "the refresh asked again");
        assert!(view.stats_generation > 0);
    });
    // The panel says it itself; the window's banner went on saying "busy" after the retry.
    shared.read_with(cx, |shared, _| assert_eq!(shared.error, None));
}

/// The Changes tab over a project in `folder`, which isn't in Git.
fn over_a_project(folder: &Path, cx: &mut TestAppContext) -> Entity<ChangesView> {
    let view = view(cx);
    let model = view.read_with(cx, |view, _| view.project.clone());
    model.update(cx, |model, _| {
        model.project = Some(Project::open(folder).unwrap());
        model.git_answer = GitAnswer::Arrived;
    });
    view
}

/// Gives the window its workers, or takes them away.
fn set_workers(view: &Entity<ChangesView>, workers: Option<Workers>, cx: &mut TestAppContext) {
    let shared = view.read_with(cx, |view, _| view.shared.clone());
    shared.update(cx, |shared, _| shared.workers = workers);
}

fn one_worker() -> Option<Workers> {
    Some(Workers::new(1, 4).expect("a worker starts"))
}

/// How many counts were started once the project is read again.
fn counts_after_a_refresh(view: &Entity<ChangesView>, cx: &mut TestAppContext) -> u64 {
    let model = view.read_with(cx, |view, _| view.project.clone());
    model.update(cx, |_, cx| cx.notify());
    cx.run_until_parked();
    view.read_with(cx, |view, _| view.stats_generation)
}

#[gpui::test]
fn regression_a_count_refused_after_another_is_retried(cx: &mut TestAppContext) {
    // With files already counted, a new one the agent reported stayed out of the list.
    let folder = tempfile::tempdir().unwrap();
    let view = over_a_project(folder.path(), cx);
    let session = view.entity_id();
    set_workers(&view, one_worker(), cx);
    let before = view.update(cx, |view, cx| {
        view.set_agent(Some(agent(session, &["a.rs"])), cx);
        view.stats_loaded(Ok(vec![changed("a.rs")]), cx);
        view.stats_generation
    });
    let (full, release) = orin_process::testing::full_workers();
    set_workers(&view, Some(full), cx);
    view.update(cx, |view, cx| {
        view.set_agent(Some(agent(session, &["a.rs", "b.rs"])), cx);
        assert_eq!(view.stats_generation, before, "no workers take the count");
    });
    // The list shown is short of the new file: it is counted again once the changes settle.
    let shared = view.read_with(cx, |view, _| view.shared.clone());
    let banner = |cx: &mut TestAppContext| shared.read_with(cx, |shared, _| shared.error.clone());
    assert_eq!(banner(cx), None);
    assert!(view.read_with(cx, |view, cx| view.project.read(cx).settling()));
    drop(release);
    set_workers(&view, one_worker(), cx);
    // Asked again by the settled changes themselves, not by a refresh.
    let model = view.read_with(cx, |view, _| view.project.clone());
    model.update(cx, |model, cx| {
        model.poll_watch_at(Saving::Idle, Instant::now() + Duration::from_secs(60), cx)
    });
    cx.run_until_parked();
    assert_eq!(
        view.read_with(cx, |view, _| view.stats_generation),
        before + 1
    );
    assert_eq!(counts_after_a_refresh(&view, cx), before + 1);
    assert_eq!(banner(cx), None, "counted again");
    assert_eq!(counts_after_a_refresh(&view, cx), before + 1, "only once");
}

#[gpui::test]
fn regression_an_earlier_answer_does_not_hide_a_refused_count(cx: &mut TestAppContext) {
    // The count still running answered for the one refused after it.
    let folder = tempfile::tempdir().unwrap();
    let view = over_a_project(folder.path(), cx);
    let session = view.entity_id();
    set_workers(&view, one_worker(), cx);
    let before = view.update(cx, |view, cx| {
        view.set_agent(Some(agent(session, &["a.rs"])), cx);
        view.stats_generation
    });
    set_workers(&view, None, cx);
    view.update(cx, |view, cx| {
        view.set_agent(Some(agent(session, &["a.rs", "b.rs"])), cx);
    });
    set_workers(&view, one_worker(), cx);
    view.update(cx, |view, cx| {
        view.stats_loaded(Ok(vec![changed("a.rs")]), cx);
        assert_eq!(view.error, None, "what was counted shows");
    });
    assert_eq!(counts_after_a_refresh(&view, cx), before + 1);
}

#[gpui::test]
fn regression_a_refused_diff_says_so_in_place_of_the_one_shown_without_a_banner(
    cx: &mut TestAppContext,
) {
    // The banner said "busy" and stayed after the next read; the diff shown before stayed as if
    // read again.
    let folder = tempfile::tempdir().unwrap();
    let view = over_a_project(folder.path(), cx);
    let session = view.entity_id();
    set_workers(&view, one_worker(), cx);
    view.update(cx, |view, cx| {
        view.set_agent(Some(agent(session, &["a.rs"])), cx);
        view.stats_loaded(Ok(vec![changed("a.rs")]), cx);
        view.diff_loaded(Ok("+a\n".into()), cx);
    });
    set_workers(&view, None, cx);
    view.update(cx, |view, cx| {
        view.read_diff(cx);
        let error = view.error.clone().unwrap_or_default();
        assert!(error.contains("Choose the file again"), "{error}");
    });
    let shared = view.read_with(cx, |view, _| view.shared.clone());
    shared.read_with(cx, |shared, _| assert_eq!(shared.error, None));
    // Read again, it no longer says it can't be.
    set_workers(&view, one_worker(), cx);
    view.update(cx, |view, cx| {
        view.read_diff(cx);
        assert_eq!(view.error, None);
    });
}

#[gpui::test]
fn regression_a_count_started_takes_back_what_a_refused_git_read_said(cx: &mut TestAppContext) {
    // "Refresh the project" stayed in place of the list while its count ran.
    let folder = tempfile::tempdir().unwrap();
    let view = over_a_project(folder.path(), cx);
    let model = view.read_with(cx, |view, _| view.project.clone());
    model.update(cx, |model, _| model.git_answer = GitAnswer::Refused);
    let session = view.entity_id();
    view.update(cx, |view, cx| {
        view.set_agent(Some(agent(session, &["a.rs"])), cx)
    });
    assert!(view.read_with(cx, |view, _| view.error.is_some()), "said");
    model.update(cx, |model, _| model.git_answer = GitAnswer::Arrived);
    set_workers(&view, one_worker(), cx);
    // Git's answer is told to the view, whose count then starts; nobody hands its answer back here.
    assert!(counts_after_a_refresh(&view, cx) > 0, "the count started");
    view.read_with(cx, |view, _| assert_eq!(view.error, None));
}

/// Whether the project was about to be read again; its changes then settle, so it no longer is.
fn read_again(view: &ChangesView, cx: &mut gpui::App) -> bool {
    view.project.update(cx, |model, cx| {
        let asked = model.settling();
        let later = Instant::now() + Duration::from_secs(60);
        model.poll_watch_at(Saving::Idle, later, cx);
        asked
    })
}

#[gpui::test]
fn regression_a_diff_or_count_that_fails_is_read_once_more(cx: &mut TestAppContext) {
    // A Git command that ran out of time on a busy machine left its failure in the diff's place
    // until the file next changed.
    let folder = tempfile::tempdir().unwrap();
    let view = over_a_project(folder.path(), cx);
    set_workers(&view, one_worker(), cx);
    let failed = || orin_project::ProjectError::Git("Git could not finish.".into());
    view.update(cx, |view, cx| {
        read_again(view, cx);
        view.show_diff(Some("a.rs".into()), String::new());
        view.diff_loaded(Err(failed()), cx);
        assert!(read_again(view, cx), "the diff is asked for again");
        view.diff_loaded(Err(failed()), cx);
        assert!(!read_again(view, cx), "one that fails for good is not");
        view.diff_loaded(Ok("+added\n".into()), cx);
        view.diff_loaded(Err(failed()), cx);
        assert!(read_again(view, cx), "asked again after one that was read");

        view.stats_loaded(Err(failed()), cx);
        assert!(read_again(view, cx), "the count is asked for again");
        view.stats_loaded(Err(failed()), cx);
        assert!(!read_again(view, cx), "one that fails for good is not");
    });
    set_workers(&view, None, cx);
}
