/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/25 16:28:54.818419
+ Revised: 	2026/12/27 03:51:22.036999
*/

//! A folder that can't be read: the banner says so once, and lets go when it can be.

use super::*;
use orin_i18n::{Language, set_current, within};
use std::path::Path;

const LOCKED: &str = "locked";

fn denied() -> ProjectError {
    ProjectError::Io {
        path: PathBuf::from(LOCKED),
        source: std::io::ErrorKind::PermissionDenied.into(),
    }
}

/// The listing of `folder` arrives.
fn listed(
    model: &Entity<ProjectModel>,
    folder: &str,
    result: Result<Vec<Entry>, ProjectError>,
    cx: &mut TestAppContext,
) {
    model.update(cx, |model, cx| {
        model.directory_listed(PathBuf::from(folder), result, cx);
    });
}

fn banner(shared: &Entity<Shared>, cx: &mut TestAppContext) -> Option<String> {
    banner_and_folders(shared, cx).0
}

#[gpui::test]
fn regression_a_folder_that_cannot_be_read_is_said_once(cx: &mut TestAppContext) {
    // Every refresh raised the banner again, however often it was dismissed.
    let (model, shared) = model(cx);
    listed(&model, LOCKED, Err(denied()), cx);
    assert!(banner(&shared, cx).is_some());
    shared.update(cx, |shared, cx| shared.clear_error(cx));
    listed(&model, LOCKED, Err(denied()), cx);
    assert_eq!(banner(&shared, cx), None);
    listed(&model, LOCKED, Err(ProjectError::OutsideRoot), cx);
    assert!(banner(&shared, cx).is_some(), "another reason is said");
}

#[gpui::test]
fn regression_a_folder_that_can_be_read_again_takes_its_error_away(cx: &mut TestAppContext) {
    // The banner stayed until it was dismissed.
    let (model, shared) = model(cx);
    listed(&model, LOCKED, Err(denied()), cx);
    listed(&model, LOCKED, Ok(Vec::new()), cx);
    assert_eq!(banner(&shared, cx), None);
    listed(&model, LOCKED, Err(denied()), cx);
    assert!(banner(&shared, cx).is_some(), "locked again");
}

#[gpui::test]
fn component_another_folder_still_unreadable_keeps_the_banner(cx: &mut TestAppContext) {
    let (model, shared) = model(cx);
    listed(&model, LOCKED, Err(denied()), cx);
    listed(&model, "also", Err(denied()), cx);
    listed(&model, LOCKED, Ok(Vec::new()), cx);
    let said = project_error_message(&denied()).to_owned();
    assert_eq!(banner(&shared, cx), Some(said));
}

#[gpui::test]
fn component_another_message_stays_when_a_folder_can_be_read_again(cx: &mut TestAppContext) {
    let (model, shared) = model(cx);
    listed(&model, LOCKED, Err(denied()), cx);
    shared.update(cx, |shared, cx| shared.fail("Other", cx));
    listed(&model, LOCKED, Ok(Vec::new()), cx);
    assert_eq!(banner(&shared, cx).as_deref(), Some("Other"));
}

#[gpui::test]
fn regression_a_folder_that_couldnt_be_read_takes_its_error_away_once_gone(
    cx: &mut TestAppContext,
) {
    // The folder left the tree, and the banner kept saying it couldn't be read.
    let (model, shared) = model(cx);
    listed(&model, LOCKED, Err(denied()), cx);
    assert!(banner(&shared, cx).is_some());
    listed(&model, LOCKED, Err(missing()), cx);
    assert_eq!(banner(&shared, cx), None);
}

#[gpui::test]
fn regression_closing_the_folder_takes_its_unreadable_folders_off_the_banner(
    cx: &mut TestAppContext,
) {
    // Welcome still said a folder no longer open couldn't be read.
    let (model, shared) = model(cx);
    listed(&model, LOCKED, Err(denied()), cx);
    model.update(cx, |model, cx| drop(model.forget(cx)));
    assert_eq!(banner(&shared, cx), None);
}

#[gpui::test]
fn regression_another_folder_takes_the_last_ones_unreadable_folders_off_the_banner(
    cx: &mut TestAppContext,
) {
    let (model, shared) = model(cx);
    listed(&model, LOCKED, Err(denied()), cx);
    let folder = tempfile::tempdir().unwrap();
    let project = Project::open(folder.path()).unwrap();
    model.update(cx, |model, cx| model.open(project, Vec::new(), cx));
    assert_eq!(banner(&shared, cx), None);
}

#[gpui::test]
fn regression_a_folder_gone_before_the_root_is_listed_takes_its_error_away(
    cx: &mut TestAppContext,
) {
    // The early return for an unlisted root skipped what the banner said of it.
    let (model, shared) = model(cx);
    listed(&model, LOCKED, Err(denied()), cx);
    model.update(cx, |model, _| model.root_listed = false);
    listed(&model, LOCKED, Err(missing()), cx);
    assert_eq!(banner(&shared, cx), None);
}

#[gpui::test]
fn regression_a_folder_said_unreadable_in_another_language_is_taken_back(cx: &mut TestAppContext) {
    // The banner was compared with the words of the language in use, so it stayed for good.
    within(Language::English, || {
        let (model, shared) = model(cx);
        listed(&model, LOCKED, Err(denied()), cx);
        let reason = |cx: &mut TestAppContext| {
            model.read_with(cx, |model, _| model.folder_state(Path::new(LOCKED)))
        };
        let before = reason(cx);
        set_current(Language::Galician);
        assert_ne!(
            reason(cx),
            before,
            "its place in the tree follows the language"
        );
        listed(&model, LOCKED, Ok(Vec::new()), cx);
        assert_eq!(banner(&shared, cx), None);
    });
}
