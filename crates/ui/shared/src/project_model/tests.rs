// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 12:23:29.179419
//+ Revised: 	2026/11/26 22:50:39.630300
// -----------------------------------------------------------------------------

//! The project model: generations, the tree it keeps, and what it reports.

mod unreadable;
mod watch_drop;

use super::{FolderState, GitAnswer, ProjectEvent, ProjectModel, Saving};
use crate::project_errors::{folder_error_message, project_error_message};
use crate::{events::Event, shared::Shared};
use gpui::{AppContext, Entity, TestAppContext};
use orin_process::background::Workers;
use orin_project::{Entry, Project, ProjectError};
use orin_settings::WorkspaceSettings;
use std::{
    cell::Cell,
    path::PathBuf,
    rc::Rc,
    time::{Duration, Instant},
};

fn model(cx: &mut TestAppContext) -> (Entity<ProjectModel>, Entity<Shared>) {
    let shared = cx.new(|_| Shared::new(WorkspaceSettings::default(), None));
    let (sender, _receiver) = crate::events::channel();
    let model = cx.new(|_| ProjectModel::new(shared.clone(), sender));
    (model, shared)
}

fn entry(name: &str) -> Entry {
    Entry {
        name: name.into(),
        relative_path: PathBuf::from(name),
        is_dir: false,
    }
}

#[gpui::test]
fn component_forgetting_the_folder_starts_a_new_generation(cx: &mut TestAppContext) {
    let (model, _) = model(cx);
    model.update(cx, |model, cx| {
        let before = model.generation;
        model.directory_listed(PathBuf::new(), Ok(vec![entry("a.rs")]), cx);
        assert_eq!(model.entries.len(), 1);
        assert!(model.forget(cx).is_none(), "no watcher was running");
        assert!(model.entries.is_empty());
        assert!(!model.is_current(before));
        assert!(model.is_current(model.generation));
    });
}

#[gpui::test]
fn component_folders_open_and_close_in_the_settings(cx: &mut TestAppContext) {
    let (model, shared) = model(cx);
    let folder = PathBuf::from("src");
    model.update(cx, |model, cx| model.toggle_folder(folder.clone(), cx));
    shared.read_with(cx, |shared, _| {
        assert_eq!(shared.settings.expanded_folders, vec![folder.clone()]);
    });
    model.update(cx, |model, cx| model.toggle_folder(folder.clone(), cx));
    shared.read_with(cx, |shared, _| {
        assert!(shared.settings.expanded_folders.is_empty())
    });
}

fn missing() -> ProjectError {
    ProjectError::Io {
        path: PathBuf::from("gone"),
        source: std::io::ErrorKind::NotFound.into(),
    }
}

/// Whether the error banner shows, and the open folders.
fn banner_and_folders(
    shared: &Entity<Shared>,
    cx: &mut TestAppContext,
) -> (Option<String>, Vec<PathBuf>) {
    shared.read_with(cx, |shared, _| {
        let open = shared.settings.expanded_folders.clone();
        (shared.error.clone(), open)
    })
}

#[gpui::test]
fn component_a_folder_that_cannot_be_read_says_why(cx: &mut TestAppContext) {
    let (model, shared) = model(cx);
    let refused = || ProjectError::Io {
        path: PathBuf::from("locked"),
        source: std::io::ErrorKind::PermissionDenied.into(),
    };
    model.update(cx, |model, cx| {
        model.directory_listed(PathBuf::from("locked"), Err(refused()), cx)
    });
    let expected = project_error_message(&refused()).to_owned();
    assert_eq!(banner_and_folders(&shared, cx).0, Some(expected));
}

#[gpui::test]
fn regression_an_open_folder_that_is_gone_leaves_the_tree_quietly(cx: &mut TestAppContext) {
    // Deleting a folder that was open raised the error banner on every refresh, for ever.
    for gone in [missing(), ProjectError::NotDirectory] {
        let (model, shared) = model(cx);
        shared.update(cx, |shared, _| {
            shared.settings.expanded_folders = ["src", "src/a", "srcs"].map(PathBuf::from).into();
        });
        model.update(cx, |model, cx| {
            model.entries.insert(PathBuf::from("src"), Vec::new());
            model.entries.insert(PathBuf::from("src/a"), Vec::new());
            model.directory_listed(PathBuf::from("src"), Err(gone), cx);
            assert!(model.entries.is_empty());
        });
        let kept = vec![PathBuf::from("srcs")];
        assert_eq!(banner_and_folders(&shared, cx), (None, kept));
    }
}

#[gpui::test]
fn component_folders_stay_open_while_the_root_is_unreachable(cx: &mut TestAppContext) {
    let (model, shared) = model(cx);
    let open = vec![PathBuf::from("src")];
    shared.update(cx, |shared, _| {
        shared.settings.expanded_folders.clone_from(&open);
    });
    model.update(cx, |model, cx| {
        model.directory_listed(PathBuf::new(), Err(missing()), cx);
        model.directory_listed(PathBuf::from("src"), Err(missing()), cx);
    });
    let (banner, folders) = banner_and_folders(&shared, cx);
    assert_eq!(banner.as_deref(), Some(project_error_message(&missing())));
    assert_eq!(folders, open);
}

#[gpui::test]
fn regression_folders_inside_a_closed_one_are_not_read(cx: &mut TestAppContext) {
    let (model, shared) = model(cx);
    shared.update(cx, |shared, _| {
        shared.settings.expanded_folders = ["a", "a/b", "closed/inside", "a/b/c", "a/x/y"]
            .map(PathBuf::from)
            .into();
    });
    let visible = model.read_with(cx, |model, cx| model.visible_folders(cx));
    assert_eq!(visible, ["a", "a/b", "a/b/c"].map(PathBuf::from));
}

/// A model showing a real folder, with one worker to read it, and the answers it sends.
fn reading_model(
    cx: &mut TestAppContext,
    folder: &std::path::Path,
) -> (Entity<ProjectModel>, std::sync::mpsc::Receiver<Event>) {
    let shared = cx.new(|_| Shared {
        workers: Some(Workers::new(1, 1).unwrap()),
        ..Shared::new(WorkspaceSettings::default(), None)
    });
    let (sender, receiver) = crate::events::channel();
    let model = cx.new(|_| ProjectModel::new(shared, sender));
    let project = Project::open(folder).unwrap();
    model.update(cx, |model, _| model.project = Some(project));
    (model, receiver)
}

#[gpui::test]
fn regression_many_open_folders_take_one_place_in_the_queue(cx: &mut TestAppContext) {
    // Each folder was a job of its own: more than the queue holds, and the rest never refreshed.
    let directory = tempfile::tempdir().unwrap();
    let names: Vec<PathBuf> = (0..40).map(|i| PathBuf::from(format!("f{i:02}"))).collect();
    for name in &names {
        std::fs::create_dir(directory.path().join(name)).unwrap();
    }
    let (model, receiver) = reading_model(cx, directory.path());
    model.update(cx, |model, cx| model.load_folders(names.clone(), cx));
    let wait = Duration::from_secs(30);
    let listed: Vec<PathBuf> = std::iter::from_fn(|| match receiver.recv_timeout(wait) {
        Ok(Event::Directory { path, .. }) => Some(path),
        _ => None,
    })
    .take(names.len())
    .collect();
    assert_eq!(listed, names, "every folder, in order, from one job");
}

#[gpui::test]
fn regression_a_read_asked_for_meanwhile_follows_the_one_in_flight(cx: &mut TestAppContext) {
    // Two reads of one folder ran at once, and the older answer could arrive last and stay.
    let directory = tempfile::tempdir().unwrap();
    let (model, receiver) = reading_model(cx, directory.path());
    model.update(cx, |model, cx| {
        for _ in 0..3 {
            model.load_directory(PathBuf::new(), cx);
        }
    });
    let mut answers = 0;
    let mut wait = Duration::from_secs(30);
    while let Ok(Event::Directory { path, result, .. }) = receiver.recv_timeout(wait) {
        answers += 1;
        model.update(cx, |model, cx| model.directory_listed(path, result, cx));
        if answers == 2 {
            wait = Duration::from_millis(300);
        }
    }
    assert_eq!(
        answers, 2,
        "the first read, and one more for the two asked meanwhile"
    );
}

#[gpui::test]
fn component_git_that_fails_is_shown_as_unavailable(cx: &mut TestAppContext) {
    let (model, _) = model(cx);
    model.update(cx, |model, cx| {
        model.git_checked(Err(ProjectError::Git("no git".into())), cx);
        assert_eq!(model.git_answer, GitAnswer::Failed);
        assert!(model.git.is_none());
        model.git_checked(Ok(None), cx);
        assert_eq!(model.git_answer, GitAnswer::Arrived);
    });
}

#[gpui::test]
fn regression_a_git_read_that_fails_is_made_once_more(cx: &mut TestAppContext) {
    // A read that ran out of time on a busy machine left Git unavailable until the next change.
    let (model, shared) = model(cx);
    shared.update(cx, |shared, _| {
        shared.workers = Some(Workers::new(1, 4).unwrap())
    });
    let failed = || Err(ProjectError::Git("Git could not finish.".into()));
    model.update(cx, |model, cx| {
        model.git_checked(failed(), cx);
        assert!(model.settling(), "asked again");
        model.watch_pending = None;
        model.git_checked(failed(), cx);
        assert!(!model.settling(), "one that fails for good is left at that");
        model.git_checked(Ok(None), cx);
        model.git_checked(failed(), cx);
        assert!(model.settling(), "asked again after one that answered");
    });
    shared.update(cx, |shared, _| drop(shared.workers.take()));
}

#[gpui::test]
fn regression_git_is_awaited_until_it_answers_for_the_open_folder(cx: &mut TestAppContext) {
    let (model, shared) = model(cx);
    let workers = Workers::new(1, 4).unwrap();
    shared.update(cx, |shared, _| shared.workers = Some(workers));
    let folder = tempfile::tempdir().unwrap();
    let project = Project::open(folder.path()).unwrap();
    model.update(cx, |model, cx| {
        model.open(project.clone(), Vec::new(), cx);
        assert_eq!(model.git_answer, GitAnswer::Awaited, "being read");
        model.git_checked(Ok(None), cx);
        assert_eq!(model.git_answer, GitAnswer::Arrived);
        model.load_git_status(cx);
        assert_eq!(model.git_answer, GitAnswer::Arrived, "known meanwhile");
        model.open(project, Vec::new(), cx);
        assert_eq!(model.git_answer, GitAnswer::Awaited, "another folder");
        drop(model.forget(cx));
        assert_eq!(model.git_answer, GitAnswer::Awaited);
    });
    shared.update(cx, |shared, _| drop(shared.workers.take()));
}

#[gpui::test]
fn regression_git_that_cannot_be_asked_is_not_awaited_for_ever(cx: &mut TestAppContext) {
    // A refusal was called Git that couldn't be read, beside a "busy" banner.
    let (model, shared) = model(cx);
    let folder = tempfile::tempdir().unwrap();
    let project = Project::open(folder.path()).unwrap();
    // No workers take the read.
    model.update(cx, |model, cx| {
        model.open(project, Vec::new(), cx);
        assert_ne!(model.git_answer, GitAnswer::Awaited);
        assert_ne!(model.git_answer, GitAnswer::Failed, "Git wasn't asked");
    });
    shared.read_with(cx, |shared, _| assert_eq!(shared.error, None));
}

#[gpui::test]
fn component_without_a_watcher_nothing_is_reread(cx: &mut TestAppContext) {
    let (model, _) = model(cx);
    let events = std::rc::Rc::new(std::cell::Cell::new(0));
    let count = events.clone();
    cx.update(|cx| {
        cx.subscribe(&model, move |_, _, _| count.set(count.get() + 1))
            .detach()
    });
    model.update(cx, |model, cx| model.poll_watch(Saving::Idle, cx));
    cx.run_until_parked();
    assert_eq!(events.get(), 0);
}

#[gpui::test]
fn component_a_folder_says_how_far_it_has_been_read(cx: &mut TestAppContext) {
    let directory = tempfile::tempdir().unwrap();
    std::fs::create_dir(directory.path().join("src")).unwrap();
    let (model, receiver) = reading_model(cx, directory.path());
    let src = PathBuf::from("src");
    let denied = || ProjectError::Io {
        path: PathBuf::from("src"),
        source: std::io::ErrorKind::PermissionDenied.into(),
    };
    model.update(cx, |model, cx| {
        assert_eq!(model.folder_state(&src), FolderState::Unread);
        model.load_directory(src.clone(), cx);
        assert_eq!(model.folder_state(&src), FolderState::Reading);
    });
    let answer = receiver.recv_timeout(Duration::from_secs(30));
    let Ok(Event::Directory { path, result, .. }) = answer else {
        panic!("the folder was never listed");
    };
    model.update(cx, |model, cx| {
        model.directory_listed(src.clone(), Err(denied()), cx);
        let reason = folder_error_message(&denied());
        assert_eq!(model.folder_state(&src), FolderState::Failed(reason));
        model.directory_listed(path, result, cx);
        assert_eq!(model.folder_state(&src), FolderState::Read);
        model.directory_listed(src.clone(), Err(denied()), cx);
        assert_eq!(
            model.folder_state(&src),
            FolderState::Read,
            "what was read before still shows"
        );
        model.forget(cx);
        assert_eq!(model.folder_state(&src), FolderState::Unread);
    });
}

#[gpui::test]
fn component_a_failed_folder_is_being_read_again_once_asked(cx: &mut TestAppContext) {
    let directory = tempfile::tempdir().unwrap();
    let (model, _receiver) = reading_model(cx, directory.path());
    let src = PathBuf::from("src");
    model.update(cx, |model, cx| {
        model.directory_listed(src.clone(), Err(ProjectError::OutsideRoot), cx);
        let failed = model.folder_state(&src);
        assert!(matches!(failed, FolderState::Failed(_)), "{failed:?}");
        model.load_directory(src.clone(), cx);
        assert_eq!(model.folder_state(&src), FolderState::Reading);
    });
}

#[gpui::test]
fn regression_a_git_read_asked_again_but_refused_is_asked_once_changes_settle(
    cx: &mut TestAppContext,
) {
    // A change seen while Git was read asked for another read; refused, it was dropped and the
    // status stayed as it was before the change.
    let (model, shared) = model(cx);
    let workers = Workers::new(1, 4).unwrap();
    shared.update(cx, |shared, _| shared.workers = Some(workers));
    let folder = tempfile::tempdir().unwrap();
    let project = Project::open(folder.path()).unwrap();
    model.update(cx, |model, cx| {
        model.open(project, Vec::new(), cx);
        model.load_git_status(cx);
    });
    let (workers, release) = orin_process::testing::full_workers();
    shared.update(cx, |shared, _| shared.workers = Some(workers));
    model.update(cx, |model, cx| model.git_checked(Ok(None), cx));
    model.read_with(cx, |model, _| assert!(model.settling(), "asked again"));
    shared.read_with(cx, |shared, _| assert_eq!(shared.error, None));
    drop(release);
    shared.update(cx, |shared, _| drop(shared.workers.take()));
}

#[gpui::test]
fn regression_a_read_no_workers_can_ever_take_is_not_asked_again(cx: &mut TestAppContext) {
    // Without a pool, the retry asked again several times a second for the whole session.
    let (model, _shared) = model(cx);
    let folder = tempfile::tempdir().unwrap();
    let project = Project::open(folder.path()).unwrap();
    model.update(cx, |model, cx| {
        model.open(project, Vec::new(), cx);
        assert_eq!(model.git_answer, GitAnswer::Refused);
        assert!(!model.settling());
    });
}

#[gpui::test]
fn regression_a_folder_listing_refused_is_asked_again_once_changes_settle(cx: &mut TestAppContext) {
    // The tree stayed as it was until the next change on disk.
    let (model, shared) = model(cx);
    let folder = tempfile::tempdir().unwrap();
    std::fs::create_dir(folder.path().join("src")).unwrap();
    let project = Project::open(folder.path()).unwrap();
    let (workers, release) = orin_process::testing::full_workers();
    shared.update(cx, |shared, _| shared.workers = Some(workers));
    model.update(cx, |model, cx| {
        model.open(project, Vec::new(), cx);
        model.watch_pending = None;
        model.load_directory(PathBuf::from("src"), cx);
        assert!(model.settling(), "asked again");
    });
    drop(release);
    shared.update(cx, |shared, _| drop(shared.workers.take()));
}

#[gpui::test]
fn regression_a_refused_git_read_is_made_once_changes_settle(cx: &mut TestAppContext) {
    // The settled changes read Git again and tell the views to read what they show.
    let (model, shared) = model(cx);
    let folder = tempfile::tempdir().unwrap();
    let project = Project::open(folder.path()).unwrap();
    let (workers, release) = orin_process::testing::full_workers();
    shared.update(cx, |shared, _| shared.workers = Some(workers));
    model.update(cx, |model, cx| model.open(project, Vec::new(), cx));
    drop(release);
    shared.update(cx, |shared, _| {
        shared.workers = Some(Workers::new(1, 4).unwrap())
    });
    let told = Rc::new(Cell::new(false));
    let heard = told.clone();
    cx.update(|cx| {
        cx.subscribe(&model, move |_, event: &ProjectEvent, _| {
            heard.set(heard.get() || *event == ProjectEvent::ChangedOnDisk)
        })
        .detach()
    });
    model.update(cx, |model, cx| {
        assert!(model.settling());
        let later = Instant::now() + Duration::from_secs(60);
        model.poll_watch_at(Saving::Idle, later, cx);
        assert!(!model.settling());
        assert!(!model.in_flight.start_git(), "Git is being read again");
    });
    assert!(told.get(), "the views are told");
    shared.update(cx, |shared, _| drop(shared.workers.take()));
}
