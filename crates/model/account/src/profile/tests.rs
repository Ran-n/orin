// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/30 01:52:42.551117
//+ Revised: 	2026/11/30 03:59:38.680399
// -----------------------------------------------------------------------------

//! The profile's steps: the remembered picture at start-up, what the service says of the account,
//! a chosen picture shown at once and put back when its upload fails, Retry, removing it, the
//! display name saved only when changed and put back on failure, and late answers dropped.

use super::{
    CacheState, Picture, Profile, ProfileAnswer, ProfileCall, ProfileJob, ProfileNotice,
    ProfileOutcome,
};
use crate::{error::AccountError, picture::PictureError, wire::Account};
use image::RgbaImage;
use std::path::PathBuf;

fn account(display_name: Option<&str>, revision: Option<u64>) -> Account {
    Account {
        username: "orin_user".into(),
        display_name: display_name.map(str::to_owned),
        created_at: String::new(),
        picture_revision: revision,
    }
}

fn picture(revision: Option<u64>) -> Picture {
    Picture::new(revision, vec![1, 2, 3], RgbaImage::new(1, 1))
}

fn outcome(call: ProfileCall, answer: ProfileAnswer) -> ProfileOutcome {
    ProfileOutcome {
        call,
        answer,
        cache: CacheState::Fine,
    }
}

fn unreachable() -> AccountError {
    AccountError::Unreachable("offline".into())
}

/// A profile showing `picture(Some(3))`, as the service has it.
fn with_picture() -> Profile {
    let mut profile = Profile::remembered(Some("Ran".into()), Some(3));
    let shown = picture(Some(3));
    profile.answered(
        0,
        outcome(ProfileCall::Fetch, ProfileAnswer::Picture(Some(shown))),
    );
    profile
}

#[test]
fn unit_the_remembered_picture_is_asked_of_the_cache_at_start() {
    assert_eq!(
        Profile::remembered(None, Some(3)).at_start(),
        Some(ProfileJob::Cached(3))
    );
    assert_eq!(Profile::remembered(None, None).at_start(), None);
}

#[test]
fn unit_a_new_revision_heard_is_fetched_and_the_same_one_is_not() {
    let mut profile = with_picture();
    assert_eq!(profile.heard(&account(Some("Ran"), Some(3))), None);
    assert_eq!(
        profile.heard(&account(Some("Ran"), Some(4))),
        Some(ProfileJob::Fetch {
            revision: Some(4),
            shown: Some(3)
        })
    );
    let fetch = profile.heard(&account(None, None));
    assert_eq!(
        fetch,
        Some(ProfileJob::Fetch {
            revision: None,
            shown: Some(3)
        }),
        "a removed picture is dropped from the cache"
    );
    assert_eq!(profile.display_name(), None, "the service's name is taken");
}

#[test]
fn unit_a_chosen_picture_shows_at_once_and_is_sent() {
    let mut profile = with_picture();
    let path = PathBuf::from("chosen.jpg");
    assert_eq!(
        profile.choose(path.clone()),
        Some(ProfileJob::Prepare(path))
    );
    assert_eq!(profile.busy(), Some(ProfileCall::Prepare));
    let chosen = picture(None);
    let upload = profile.answered(
        0,
        outcome(
            ProfileCall::Prepare,
            ProfileAnswer::Prepared(Ok(chosen.clone())),
        ),
    );
    assert_eq!(upload, Some(ProfileJob::Upload(chosen.png.clone())));
    assert_eq!(
        profile.picture(),
        Some(&chosen),
        "shown before the service has it"
    );
    assert_eq!(profile.busy(), Some(ProfileCall::Upload));
    let saved = ProfileAnswer::Saved(account(Some("Ran"), Some(4)));
    assert_eq!(
        profile.answered(0, outcome(ProfileCall::Upload, saved)),
        None
    );
    assert_eq!(profile.busy(), None);
    assert_eq!(profile.revision(), Some(4));
    assert_eq!(profile.picture().and_then(|shown| shown.revision), Some(4));
}

#[test]
fn unit_a_failed_upload_puts_the_old_picture_back_and_offers_retry() {
    let mut profile = with_picture();
    let old = profile.picture().cloned();
    profile.choose(PathBuf::from("chosen.png"));
    let chosen = picture(None);
    profile.answered(
        0,
        outcome(
            ProfileCall::Prepare,
            ProfileAnswer::Prepared(Ok(chosen.clone())),
        ),
    );
    profile.answered(
        0,
        outcome(ProfileCall::Upload, ProfileAnswer::Failed(unreachable())),
    );
    assert_eq!(profile.picture(), old.as_ref(), "the old picture returns");
    assert!(profile.can_retry());
    let sentence = profile
        .notice()
        .map(ProfileNotice::sentence)
        .unwrap_or_default();
    assert!(
        sentence.starts_with("The picture wasn't saved."),
        "{sentence}"
    );
    assert_eq!(profile.retry(), Some(ProfileJob::Upload(chosen.png)));
    assert_eq!(profile.notice(), None);
}

#[test]
fn unit_a_picture_that_can_t_be_used_is_said_and_nothing_is_sent() {
    let mut profile = with_picture();
    profile.choose(PathBuf::from("notes.txt"));
    let refused = ProfileAnswer::Prepared(Err(PictureError::NotAPicture));
    assert_eq!(
        profile.answered(0, outcome(ProfileCall::Prepare, refused)),
        None
    );
    assert_eq!(
        profile.notice(),
        Some(&ProfileNotice::Picture(PictureError::NotAPicture))
    );
    assert!(!profile.can_retry());
    assert_eq!(profile.picture().and_then(|shown| shown.revision), Some(3));
}

#[test]
fn unit_removing_shows_the_letter_at_once_and_a_failure_puts_the_picture_back() {
    let mut profile = with_picture();
    assert_eq!(profile.remove(), Some(ProfileJob::Remove));
    assert_eq!(profile.picture(), None);
    assert_eq!(
        profile.choose(PathBuf::from("x.png")),
        None,
        "one change at a time"
    );
    profile.answered(
        0,
        outcome(ProfileCall::Remove, ProfileAnswer::Failed(unreachable())),
    );
    assert_eq!(profile.picture().and_then(|shown| shown.revision), Some(3));
    assert_eq!(profile.retry(), Some(ProfileJob::Remove));
    assert_eq!(profile.picture(), None);
    profile.answered(0, outcome(ProfileCall::Remove, ProfileAnswer::Removed));
    assert_eq!(profile.revision(), None);
    assert_eq!(profile.remove(), None, "nothing left to remove");
}

#[test]
fn unit_the_name_is_sent_only_when_it_changed_and_returns_when_refused() {
    let mut profile = with_picture();
    assert_eq!(profile.rename("  Ran "), None, "unchanged sends nothing");
    assert_eq!(
        profile.rename(&"x".repeat(41)),
        None,
        "too long sends nothing"
    );
    assert_eq!(
        profile.rename("Ran Hash"),
        Some(ProfileJob::Rename(Some("Ran Hash".into())))
    );
    assert_eq!(profile.display_name(), Some("Ran Hash"), "shown at once");
    let refused = AccountError::Service(crate::Code::BadDisplayName);
    profile.answered(
        0,
        outcome(ProfileCall::Rename, ProfileAnswer::Failed(refused)),
    );
    assert_eq!(profile.display_name(), Some("Ran"));
    assert_eq!(
        profile.retry(),
        Some(ProfileJob::Rename(Some("Ran Hash".into())))
    );
    assert_eq!(profile.display_name(), Some("Ran Hash"));
    let saved = ProfileAnswer::Saved(account(Some("Ran Hash"), Some(3)));
    profile.answered(0, outcome(ProfileCall::Rename, saved));
    assert_eq!(profile.busy(), None);
    assert_eq!(
        profile.rename(""),
        Some(ProfileJob::Rename(None)),
        "empty clears it"
    );
}

#[test]
fn unit_a_fetch_while_offline_keeps_the_cached_picture_quietly() {
    let mut profile = with_picture();
    let failed = ProfileAnswer::Failed(unreachable());
    profile.answered(0, outcome(ProfileCall::Fetch, failed));
    assert_eq!(profile.notice(), None);
    assert!(profile.picture().is_some());
    let refused = ProfileAnswer::Failed(AccountError::Unreadable);
    profile.answered(0, outcome(ProfileCall::Fetch, refused));
    assert!(profile.notice().is_some(), "any other failure is said");
}

#[test]
fn unit_a_cache_that_failed_is_said() {
    let mut profile = with_picture();
    let mut kept = outcome(ProfileCall::Fetch, ProfileAnswer::Unchanged);
    kept.cache = CacheState::Failed;
    profile.answered(0, kept);
    assert_eq!(profile.notice(), Some(&ProfileNotice::NotCached));
}

#[test]
fn unit_signing_out_forgets_the_profile_and_drops_late_answers() {
    let mut profile = with_picture();
    profile.choose(PathBuf::from("x.png"));
    profile.signed_out();
    assert_eq!(profile.picture(), None);
    assert_eq!(profile.display_name(), None);
    assert_eq!(profile.busy(), None);
    let late = ProfileAnswer::Prepared(Ok(picture(None)));
    assert_eq!(
        profile.answered(0, outcome(ProfileCall::Prepare, late)),
        None
    );
    assert_eq!(profile.picture(), None, "the late answer changed nothing");
    assert_eq!(profile.generation(), 1);
}
