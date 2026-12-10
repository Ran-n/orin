/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/10 00:31:17.454053
+ Revised: 	2026/12/10 00:31:17.454053
*/

//! The picture's cache folder when it can't be written, read or cleared: each failure is said once
//! and the picture the service holds is still kept, drawn or removed; signing out still signs out.

use super::PASSWORD;
use super::picture_setup::{
    DELETE_PICTURE, file_as_folder, picture_bytes, plain, sign_in, signed_in, stuck_folder,
};
use orin_account::{
    AccountError, Answer, Code, Job, ProfileAnswer, ProfileJob,
    profile::CacheState,
    testing::{FakeService, Fault},
};

#[test]
fn integration_a_folder_that_cannot_be_written_is_said_once_and_the_upload_is_kept() {
    let (service, root) = (FakeService::start(), tempfile::tempdir().unwrap());
    let mut worker = signed_in(&service, &file_as_folder(root.path()));
    let outcome = worker.run_profile(ProfileJob::Upload(picture_bytes()));
    assert!(
        matches!(outcome.answer, ProfileAnswer::Saved(_)),
        "the service kept it: {:?}",
        outcome.answer
    );
    assert_eq!(outcome.cache, CacheState::Failed);
    assert!(service.picture("orin_user").is_some());
}

#[test]
fn integration_a_damaged_folder_entry_is_fetched_again_and_said_once() {
    let (service, root) = (FakeService::start(), tempfile::tempdir().unwrap());
    service.add_account("orin_user", PASSWORD);
    let mut uploader = plain(&service, Some(root.path()));
    sign_in(&mut uploader);
    uploader.run_profile(ProfileJob::Upload(picture_bytes()));
    let (revision, served) = service.picture("orin_user").unwrap();
    let mut worker = plain(&service, Some(&stuck_folder(root.path(), revision)));
    sign_in(&mut worker);
    let outcome = worker.run_profile(ProfileJob::Fetch {
        revision: Some(revision),
        shown: None,
    });
    assert!(
        matches!(outcome.answer, ProfileAnswer::Picture(Some(ref picture)) if *picture.png == *served),
        "the picture is still drawn: {:?}",
        outcome.answer
    );
    assert_eq!(outcome.cache, CacheState::Failed);
}

#[test]
fn integration_removing_a_picture_the_folder_cannot_clear_says_so_and_still_removes_it() {
    let (service, root) = (FakeService::start(), tempfile::tempdir().unwrap());
    signed_in(&service, root.path()).run_profile(ProfileJob::Upload(picture_bytes()));
    let mut worker = plain(&service, Some(&stuck_folder(root.path(), 9)));
    sign_in(&mut worker);
    let outcome = worker.run_profile(ProfileJob::Remove);
    assert_eq!(outcome.answer, ProfileAnswer::Removed);
    assert_eq!(outcome.cache, CacheState::Failed);
    assert_eq!(service.picture("orin_user"), None);
}

#[test]
fn integration_signing_out_with_a_folder_that_cannot_be_cleared_still_signs_out() {
    let (service, root) = (FakeService::start(), tempfile::tempdir().unwrap());
    let mut worker = signed_in(&service, &stuck_folder(root.path(), 9));
    assert_eq!(
        worker.run(Job::SignOut, &|| false).answer,
        Answer::SignedOut
    );
    assert_eq!(service.sessions_of("orin_user"), 0);
    assert_eq!(worker.run(Job::Check, &|| false).answer, Answer::NoToken);
}

#[test]
fn integration_a_removal_the_service_refuses_keeps_the_picture_here() {
    let (service, root) = (FakeService::start(), tempfile::tempdir().unwrap());
    let mut worker = signed_in(&service, root.path());
    worker.run_profile(ProfileJob::Upload(picture_bytes()));
    let revision = service.picture("orin_user").unwrap().0;
    service.fail(
        DELETE_PICTURE,
        Fault::Answer {
            status: 503,
            code: "busy",
            retry_after: None,
        },
    );
    let outcome = worker.run_profile(ProfileJob::Remove);
    assert_eq!(
        outcome.answer,
        ProfileAnswer::Failed(AccountError::Service(Code::Busy))
    );
    assert!(root.path().join(format!("picture-{revision}.png")).exists());
}

#[test]
fn integration_an_upload_without_a_cache_folder_is_saved_and_kept_nowhere() {
    let service = FakeService::start();
    service.add_account("orin_user", PASSWORD);
    let mut worker = plain(&service, None);
    sign_in(&mut worker);
    let outcome = worker.run_profile(ProfileJob::Upload(picture_bytes()));
    assert!(matches!(outcome.answer, ProfileAnswer::Saved(_)));
    assert_eq!(outcome.cache, CacheState::Fine);
}

#[test]
fn integration_a_removal_with_no_picture_on_the_service_is_removed_all_the_same() {
    let (service, root) = (FakeService::start(), tempfile::tempdir().unwrap());
    let mut worker = signed_in(&service, root.path());
    let outcome = worker.run_profile(ProfileJob::Remove);
    assert_eq!(outcome.answer, ProfileAnswer::Removed);
    assert_eq!(outcome.cache, CacheState::Fine);
}
