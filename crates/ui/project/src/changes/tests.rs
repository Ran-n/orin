/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/17 14:53:55.383551
+ Revised: 	2026/12/27 04:09:30.717806
*/

//! The Changes tab as a component: the agent the window tells it about, with none selected,
//! stale and failed answers, and what it reads for a project in and out of Git.

use super::{ChangedFile, ChangesView, SelectedAgent, Tracking, fetch};
use crate::{project_model::ProjectModel, shared::Shared};
use gpui::{AppContext, Entity, TestAppContext};
use orin_i18n::{Language, within};
use orin_project::{FileStatus, GitStatus, LineChange, Project, ProjectError};
use orin_settings::WorkspaceSettings;
use std::{fs, path::PathBuf};

pub(super) fn view(cx: &mut TestAppContext) -> Entity<ChangesView> {
    let shared = cx.new(|_| Shared::new(WorkspaceSettings::default(), None));
    let (sender, _receiver) = crate::events::channel();
    let project = cx.new(|_| ProjectModel::new(shared.clone(), sender.clone()));
    cx.new(|cx| ChangesView::new((shared, Default::default(), sender), project, cx))
}

pub(super) fn changed(path: &str) -> ChangedFile {
    ChangedFile {
        reported: PathBuf::from(path),
        path: PathBuf::from(path),
        change: Some(LineChange::Lines {
            added: 1,
            removed: 0,
        }),
        gone: false,
    }
}

#[gpui::test]
fn component_without_a_selected_agent_nothing_is_listed(cx: &mut TestAppContext) {
    let view = view(cx);
    view.update(cx, |view, cx| {
        assert_eq!(view.count(cx), 0);
        assert!(view.chosen_file().is_none());
        assert!(!view.is_git());
        view.choose(PathBuf::from("src/main.rs"), cx);
        assert!(view.chosen.is_empty(), "nothing to remember the choice for");
    });
}

#[gpui::test]
fn component_the_window_tells_it_the_selected_agents_files(cx: &mut TestAppContext) {
    let view = view(cx);
    let session = view.entity_id();
    view.update(cx, |view, cx| {
        let agent = SelectedAgent {
            session,
            changed_files: vec![PathBuf::from("a.rs"), PathBuf::from("b.rs")],
            reviewed: Vec::new(),
            revertible: Vec::new(),
            working: Vec::new(),
        };
        view.set_agent(Some(agent), cx);
        assert_eq!(
            view.count(cx),
            2,
            "the tab's badge counts the reported files"
        );
        view.choose(PathBuf::from("b.rs"), cx);
        assert_eq!(view.chosen.get(&session), Some(&PathBuf::from("b.rs")));
        view.set_agent(None, cx);
        assert_eq!(view.count(cx), 0, "no agent selected, nothing listed");
    });
}

#[gpui::test]
fn regression_a_closed_folders_choices_go_with_it(cx: &mut TestAppContext) {
    let view = view(cx);
    let session = view.entity_id();
    view.update(cx, |view, cx| {
        let agent = SelectedAgent {
            session,
            changed_files: vec![PathBuf::from("a.rs")],
            reviewed: Vec::new(),
            revertible: Vec::new(),
            working: Vec::new(),
        };
        view.set_agent(Some(agent), cx);
        view.choose(PathBuf::from("a.rs"), cx);
    });
    let model = view.read_with(cx, |view, _| view.project.clone());
    model.update(cx, |_, cx| cx.notify());
    cx.run_until_parked();
    view.read_with(cx, |view, _| {
        assert_eq!(view.chosen.len(), 1, "the same folder keeps them")
    });
    model.update(cx, |model, cx| drop(model.forget(cx)));
    cx.run_until_parked();
    view.read_with(cx, |view, _| assert!(view.chosen.is_empty()));
}

#[gpui::test]
fn component_files_that_cannot_be_counted_say_why(cx: &mut TestAppContext) {
    let view = view(cx);
    view.update(cx, |view, cx| {
        view.stats_loaded(Err(ProjectError::OutsideRoot), cx);
        assert!(view.error.is_some());
        view.stats_loaded(Ok(vec![changed("a.rs")]), cx);
        assert_eq!(view.error, None, "a later count clears the reason");
        assert_eq!(view.files, vec![changed("a.rs")]);
    });
}

#[gpui::test]
fn component_a_diff_that_cannot_be_read_takes_the_diffs_place(cx: &mut TestAppContext) {
    let view = view(cx);
    view.update(cx, |view, cx| {
        view.diff_loaded(Ok("+added\n".into()), cx);
        assert!(view.diff_text.ends_with("+added\n"));
        view.diff_loaded(Err(ProjectError::InvalidPath), cx);
        assert!(view.error.is_some());
        assert!(
            view.diff_text.is_empty(),
            "never the old diff beside the reason"
        );
    });
}

#[test]
fn unit_outside_git_files_have_no_counts() {
    let directory = tempfile::TempDir::new().unwrap();
    fs::write(directory.path().join("notes.txt"), "hello\n").unwrap();
    let project = Project::open(directory.path()).unwrap();
    let files = fetch::count(
        &project,
        vec![directory.path().join("notes.txt")],
        Tracking::Untracked,
    )
    .unwrap();
    assert_eq!(files[0].path, PathBuf::from("notes.txt"));
    assert_eq!(files[0].change, None, "no counts outside Git");
}

#[gpui::test]
fn component_outside_git_the_file_is_shown_under_a_note_in_the_language_in_use(
    cx: &mut TestAppContext,
) {
    let directory = tempfile::TempDir::new().unwrap();
    fs::write(directory.path().join("notes.txt"), "hello\n").unwrap();
    let project = Project::open(directory.path()).unwrap();
    let path = std::path::Path::new("notes.txt");
    let read = fetch::diff(&project, path, Tracking::Untracked).unwrap();
    view(cx).update(cx, |view, cx| {
        view.diff_loaded(Ok(read), cx);
        let english = "Not a Git repository: showing the file as it is now\n\nhello\n";
        assert_eq!(view.diff_text, english);
        within(Language::Galician, || {
            view.say_diff_again();
            let text = &view.diff_text;
            assert!(text.starts_with("Non é un repositorio") && text.ends_with("\n\nhello\n"));
        });
        view.say_diff_again();
        assert_eq!(view.diff_text, english);
    });
}

#[test]
fn regression_a_reported_file_outside_the_project_is_left_out() {
    let directory = tempfile::TempDir::new().unwrap();
    let project = Project::open(directory.path()).unwrap();
    let outside = directory.path().parent().unwrap().join("elsewhere.rs");
    assert!(
        fetch::count(&project, vec![outside], Tracking::Untracked)
            .unwrap()
            .is_empty()
    );
}

#[test]
fn regression_the_project_folder_among_the_reported_changes_hides_no_file() {
    // The folder itself was taken for a changed file, and Git's counts failed for all of them.
    let directory = tempfile::TempDir::new().unwrap();
    fs::write(directory.path().join("a.rs"), "one\n").unwrap();
    let project = Project::open(directory.path()).unwrap();
    let reported = vec![
        directory.path().to_path_buf(),
        directory.path().join("a.rs"),
    ];
    let files = fetch::count(&project, reported, Tracking::Untracked).unwrap();
    let paths: Vec<_> = files.into_iter().map(|file| file.path).collect();
    assert_eq!(paths, [PathBuf::from("a.rs")]);
}

pub(super) fn agent(session: gpui::EntityId, files: &[&str]) -> SelectedAgent {
    SelectedAgent {
        session,
        changed_files: files.iter().map(PathBuf::from).collect(),
        reviewed: Vec::new(),
        revertible: Vec::new(),
        working: Vec::new(),
    }
}

#[gpui::test]
fn regression_files_all_outside_the_project_dont_load_forever(cx: &mut TestAppContext) {
    let view = view(cx);
    let session = view.entity_id();
    view.update(cx, |view, cx| {
        view.set_agent(Some(agent(session, &["/elsewhere/a.rs"])), cx);
        assert_eq!(view.empty_list_note(cx), "Loading…");
        view.stats_loaded(Ok(Vec::new()), cx);
        let note = view.empty_list_note(cx);
        assert!(note.contains("outside this project"), "{note}");
    });
}

#[gpui::test]
fn regression_nothing_of_the_agent_before_stays(cx: &mut TestAppContext) {
    // Its diff stayed under the next agent's file, and its error in place of the diff.
    let view = view(cx);
    let (first, second) = (view.entity_id(), cx.new(|_| ()).entity_id());
    view.update(cx, |view, cx| {
        view.set_agent(Some(agent(first, &["a.rs"])), cx);
        view.stats_loaded(Ok(vec![changed("a.rs")]), cx);
        view.diff_loaded(Ok("+first\n".into()), cx);
        view.stats_loaded(Err(ProjectError::OutsideRoot), cx);
        let generations = (view.stats_generation, view.diff_generation);
        view.set_agent(Some(agent(second, &["b.rs"])), cx);
        assert!(view.diff_text.is_empty() && view.files.is_empty());
        assert_eq!(view.error, None);
        assert!(view.stats_generation > generations.0, "late counts dropped");
        assert!(view.diff_generation > generations.1, "a late diff dropped");
    });
}

#[gpui::test]
fn regression_another_files_diff_never_shows_under_the_chosen_one(cx: &mut TestAppContext) {
    let folder = tempfile::tempdir().unwrap();
    let view = view(cx);
    let session = view.entity_id();
    let model = view.read_with(cx, |view, _| view.project.clone());
    model.update(cx, |model, _| {
        model.project = Some(Project::open(folder.path()).unwrap());
    });
    view.update(cx, |view, cx| {
        view.set_agent(Some(agent(session, &["a.rs", "b.rs"])), cx);
        view.stats_loaded(Ok(vec![changed("a.rs"), changed("b.rs")]), cx);
        view.diff_loaded(Ok("+of a\n".into()), cx);
        let asked = view.diff_generation;
        view.choose(PathBuf::from("b.rs"), cx);
        assert!(!view.diff_text.contains("of a"), "{}", view.diff_text);
        assert!(view.diff_generation > asked, "a late answer is dropped");
        // Without workers nothing is read, which is said rather than loading forever.
        assert!(view.error.is_some());
    });
}

#[gpui::test]
fn regression_a_deleted_file_is_never_asked_to_open(cx: &mut TestAppContext) {
    // Double-clicking its row asked for a file that isn't there; only the title was guarded.
    let view = view(cx);
    let model = view.read_with(cx, |view, _| view.project.clone());
    model.update(cx, |model, _| {
        let mut git = GitStatus::default();
        git.files.insert("gone.rs".into(), FileStatus::Deleted);
        git.files.insert("here.rs".into(), FileStatus::Modified);
        model.git = Some(git);
    });
    view.read_with(cx, |view, cx| {
        assert!(!view.openable(&PathBuf::from("gone.rs"), cx));
        assert!(view.openable(&PathBuf::from("here.rs"), cx));
    });
}

#[gpui::test]
fn regression_a_deleted_file_outside_git_is_never_asked_to_open(cx: &mut TestAppContext) {
    // Without Git nothing said it was deleted, so Open file read a missing file.
    let view = view(cx);
    view.update(cx, |view, _| {
        view.files = vec![ChangedFile {
            gone: true,
            ..changed("gone.rs")
        }];
    });
    view.read_with(cx, |view, cx| {
        assert!(!view.openable(&PathBuf::from("gone.rs"), cx));
    });
}
