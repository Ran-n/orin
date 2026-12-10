/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/10 00:31:17.890218
+ Revised: 	2026/12/10 00:31:17.890218
*/

//! The profile card's states: a change waits for its answer, shows at once, is put back with its
//! reason when it fails and sent again on Retry; a late answer after signing out changes nothing;
//! and each profile request and notice has its name and words.

use orin_account::{
    AccountError, Code, Profile, ProfileAnswer, ProfileJob,
    picture::PictureError,
    profile::{CacheState, ProfileCall, ProfileNotice, ProfileOutcome},
    wire::Account,
};
use std::path::PathBuf;

fn account(display_name: Option<&str>, revision: Option<u64>) -> Account {
    Account {
        username: "orin_user".into(),
        display_name: display_name.map(str::to_owned),
        created_at: String::new(),
        picture_revision: revision,
    }
}

fn failed(call: ProfileCall, error: AccountError) -> ProfileOutcome {
    ProfileOutcome {
        call,
        answer: ProfileAnswer::Failed(error),
        cache: CacheState::Fine,
    }
}

#[test]
fn unit_a_profile_change_refuses_every_other_change_while_it_runs() {
    let mut profile = Profile::remembered(Some("Ran".into()), Some(3));
    assert_eq!(profile.at_start(), Some(ProfileJob::Cached(3)));
    let path = PathBuf::from("pic.png");
    assert_eq!(
        profile.choose(path.clone()),
        Some(ProfileJob::Prepare(path))
    );
    assert_eq!(profile.busy(), Some(ProfileCall::Prepare));
    assert_eq!(profile.rename("Other"), None);
    assert_eq!(profile.remove(), None);
    assert_eq!(profile.retry(), None);
    assert!(!profile.can_retry());
    assert_eq!(profile.heard(&account(Some("Server"), Some(4))), None);
    assert_eq!(profile.revision(), Some(3), "the change decides what shows");
    assert_eq!(profile.display_name(), Some("Server"));
}

#[test]
fn unit_a_name_is_sent_only_when_it_changed_and_is_allowed() {
    let mut profile = Profile::remembered(Some("Ran".into()), None);
    assert_eq!(profile.rename("Ran"), None, "unchanged");
    assert_eq!(profile.rename(&"x".repeat(41)), None, "too long");
    assert_eq!(
        profile.rename("Ran Hash"),
        Some(ProfileJob::Rename(Some("Ran Hash".into())))
    );
}

#[test]
fn unit_a_failed_rename_is_put_back_with_its_reason_and_retried() {
    let mut profile = Profile::remembered(Some("Ran".into()), None);
    profile.rename("New name");
    assert_eq!(profile.display_name(), Some("New name"), "shown at once");
    let generation = profile.generation();
    let outcome = failed(ProfileCall::Rename, AccountError::Service(Code::Busy));
    assert_eq!(profile.answered(generation, outcome), None);
    assert_eq!(profile.display_name(), Some("Ran"), "put back");
    assert!(profile.can_retry());
    let notice = profile.notice().cloned().expect("the reason is shown");
    assert!(
        notice
            .sentence()
            .starts_with("The display name wasn't saved.")
    );
    assert_eq!(
        profile.retry(),
        Some(ProfileJob::Rename(Some("New name".into())))
    );
    assert_eq!(profile.display_name(), Some("New name"));
}

#[test]
fn unit_a_failed_removal_puts_the_picture_back_and_retry_sends_it_again() {
    let mut profile = Profile::remembered(None, Some(3));
    assert_eq!(profile.remove(), Some(ProfileJob::Remove));
    let generation = profile.generation();
    let outcome = failed(
        ProfileCall::Remove,
        AccountError::Unreachable("down".into()),
    );
    profile.answered(generation, outcome);
    assert!(profile.can_retry());
    assert_eq!(profile.retry(), Some(ProfileJob::Remove));
    assert_eq!(profile.busy(), Some(ProfileCall::Remove));
}

#[test]
fn unit_dismissing_a_profile_notice_forgets_it() {
    let mut profile = Profile::remembered(Some("Ran".into()), None);
    profile.rename("Other");
    let generation = profile.generation();
    profile.answered(
        generation,
        failed(ProfileCall::Rename, AccountError::Service(Code::Busy)),
    );
    assert!(profile.notice().is_some());
    profile.dismiss();
    assert!(profile.notice().is_none());
}

#[test]
fn unit_a_cache_that_kept_nothing_is_said_on_the_profile() {
    let mut profile = Profile::remembered(None, None);
    let generation = profile.generation();
    let outcome = ProfileOutcome {
        call: ProfileCall::Upload,
        answer: ProfileAnswer::Saved(account(None, Some(2))),
        cache: CacheState::Failed,
    };
    profile.answered(generation, outcome);
    let notice = profile.notice().expect("said once");
    assert_eq!(notice.code(), "not_cached");
    assert!(notice.sentence().contains("fetches it again"));
}

#[test]
fn unit_each_profile_call_and_notice_has_its_name_and_words() {
    let keys = [
        (ProfileCall::Prepare, "prepare_picture"),
        (ProfileCall::Upload, "upload_picture"),
        (ProfileCall::Remove, "remove_picture"),
        (ProfileCall::Rename, "rename"),
        (ProfileCall::Fetch, "fetch_picture"),
    ];
    for (call, key) in keys {
        assert_eq!(call.key(), key);
    }
    let fetch = ProfileNotice::Failed {
        call: ProfileCall::Fetch,
        error: AccountError::Unreadable,
    };
    assert!(
        fetch
            .sentence()
            .starts_with("The picture couldn't be fetched.")
    );
    assert_eq!(fetch.code(), "unreadable");
    let large = ProfileNotice::Picture(PictureError::FileTooLarge);
    assert_eq!(large.sentence(), PictureError::FileTooLarge.sentence());
    assert_eq!(large.code(), PictureError::FileTooLarge.code());
    assert_eq!(ProfileNotice::NotCached.code(), "not_cached");
}

#[test]
fn unit_signing_out_drops_the_profile_and_any_late_answer() {
    let mut profile = Profile::remembered(Some("Ran".into()), Some(3));
    profile.choose("pic.png".into());
    let generation = profile.generation();
    profile.signed_out();
    assert_eq!(profile.display_name(), None);
    assert_eq!(profile.busy(), None);
    assert_ne!(profile.generation(), generation);
    let late = ProfileOutcome {
        call: ProfileCall::Upload,
        answer: ProfileAnswer::Saved(account(Some("Late"), Some(9))),
        cache: CacheState::Fine,
    };
    assert_eq!(profile.answered(generation, late), None);
    assert_eq!(
        profile.display_name(),
        None,
        "the late answer changed nothing"
    );
}
