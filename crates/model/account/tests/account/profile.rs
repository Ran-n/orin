// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/30 03:59:35.504460
//+ Revised: 	2026/11/30 03:59:35.504460
// -----------------------------------------------------------------------------

//! The profile against the stand-in: renaming, uploading, fetching with its 304, removing; and the
//! worker's cache: an uploaded picture kept, a damaged one fetched again, a failed upload keeping
//! the old one, and signing out deleting it.

use super::{PASSWORD, credentials, replay::png, service};
use orin_account::{
    AccountClient, AccountError, Code, Job, PictureCache, ProfileAnswer, ProfileJob, Worker,
    client::Fetched, picture, testing::FakeService, testing::Fault,
};
use orin_credentials::memory::MemoryStore;
use std::sync::Arc;

fn worker(service: &FakeService, cache: &PictureCache) -> Worker {
    let store = Arc::new(MemoryStore::default());
    Worker::new(AccountClient::new(&service.endpoint()), store).with_cache(Some(cache.clone()))
}

fn signed_in(service: &FakeService, cache: &PictureCache) -> Worker {
    service.add_account("orin_user", PASSWORD);
    let mut worker = worker(service, cache);
    worker.run(Job::SignIn(credentials("orin_user", PASSWORD)), &|| false);
    worker
}

fn a_picture() -> Arc<[u8]> {
    picture::prepare(&png(400, 300)).unwrap().into()
}

#[test]
fn integration_rename_and_clear_the_display_name() {
    let (service, client) = service();
    let made = client
        .register(&credentials("orin_user", PASSWORD))
        .unwrap();
    let renamed = client.rename(&made.token, Some("Ran Hash")).unwrap();
    assert_eq!(renamed.display_name.as_deref(), Some("Ran Hash"));
    assert_eq!(
        service.display_name("orin_user").as_deref(),
        Some("Ran Hash")
    );
    let long = "x".repeat(41);
    let refused = client.rename(&made.token, Some(&long)).unwrap_err();
    assert_eq!(refused, AccountError::Service(Code::BadDisplayName));
    assert_eq!(client.rename(&made.token, None).unwrap().display_name, None);
}

#[test]
fn integration_upload_fetch_with_a_304_and_remove_the_picture() {
    let (service, client) = service();
    let made = client
        .register(&credentials("orin_user", PASSWORD))
        .unwrap();
    let png = a_picture();
    let account = client.upload_picture(&made.token, &png).unwrap();
    let revision = account.picture_revision.expect("a revision");
    let fetched = client.picture(&made.token, None).unwrap();
    assert_eq!(
        fetched,
        Fetched::Picture {
            revision,
            png: png.to_vec()
        }
    );
    assert_eq!(
        client.picture(&made.token, Some(revision)).unwrap(),
        Fetched::NotModified
    );
    client.delete_picture(&made.token).unwrap();
    let gone = client.picture(&made.token, None).unwrap_err();
    assert_eq!(gone, AccountError::Service(Code::NoPicture));
    let wrong = client
        .upload_picture(&made.token, &png_of_size())
        .unwrap_err();
    assert_eq!(wrong, AccountError::Service(Code::WrongSize));
    assert_eq!(service.picture("orin_user"), None);
}

fn png_of_size() -> Vec<u8> {
    png(128, 128)
}

#[test]
fn integration_an_uploaded_picture_is_cached_and_a_second_computer_fetches_it() {
    let (service, folder) = (FakeService::start(), tempfile::tempdir().unwrap());
    let cache = PictureCache::new(folder.path());
    let mut worker = signed_in(&service, &cache);
    let png = a_picture();
    let saved = worker.run_profile(ProfileJob::Upload(png.clone())).answer;
    let ProfileAnswer::Saved(account) = saved else {
        panic!("saved: {saved:?}");
    };
    let revision = account.picture_revision.unwrap();
    assert!(
        cache.load(revision).unwrap().is_some(),
        "kept for the next start"
    );
    // Another computer, with a cache of its own, fetches it.
    let other_folder = tempfile::tempdir().unwrap();
    let other = PictureCache::new(other_folder.path());
    let mut second = worker_signed_in_again(&service, &other);
    let fetched = second.run_profile(ProfileJob::Fetch {
        revision: Some(revision),
        shown: None,
    });
    assert!(
        matches!(fetched.answer, ProfileAnswer::Picture(Some(ref picture)) if *picture.png == *png)
    );
    assert!(other.load(revision).unwrap().is_some());
}

fn worker_signed_in_again(service: &FakeService, cache: &PictureCache) -> Worker {
    let mut worker = worker(service, cache);
    worker.run(Job::SignIn(credentials("orin_user", PASSWORD)), &|| false);
    worker
}

#[test]
fn integration_a_damaged_cached_picture_is_fetched_again() {
    let (service, folder) = (FakeService::start(), tempfile::tempdir().unwrap());
    let cache = PictureCache::new(folder.path());
    let mut worker = signed_in(&service, &cache);
    let png = a_picture();
    worker.run_profile(ProfileJob::Upload(png.clone()));
    let revision = service.picture("orin_user").unwrap().0;
    let file = folder.path().join(format!("picture-{revision}.png"));
    std::fs::write(&file, b"not a picture any more").unwrap();
    let before = service.requests();
    let from_cache = worker.run_profile(ProfileJob::Cached(revision)).answer;
    assert_eq!(
        from_cache,
        ProfileAnswer::Picture(None),
        "the damaged copy isn't drawn"
    );
    assert!(!file.exists(), "and is deleted");
    assert_eq!(
        service.requests(),
        before,
        "the cache alone is asked at start-up"
    );
    let fetched = worker.run_profile(ProfileJob::Fetch {
        revision: Some(revision),
        shown: None,
    });
    assert!(matches!(fetched.answer, ProfileAnswer::Picture(Some(_))));
    assert_eq!(std::fs::read(&file).unwrap(), png.to_vec(), "kept again");
}

#[test]
fn integration_a_failed_upload_keeps_the_old_picture_on_the_service_and_here() {
    let (service, folder) = (FakeService::start(), tempfile::tempdir().unwrap());
    let cache = PictureCache::new(folder.path());
    let mut worker = signed_in(&service, &cache);
    worker.run_profile(ProfileJob::Upload(a_picture()));
    let (revision, old) = service.picture("orin_user").unwrap();
    service.fail(
        "PUT /v1/account/picture",
        Fault::Answer {
            status: 503,
            code: "busy",
            retry_after: None,
        },
    );
    let failed = worker.run_profile(ProfileJob::Upload(
        picture::prepare(&png(90, 90)).unwrap().into(),
    ));
    assert_eq!(
        failed.answer,
        ProfileAnswer::Failed(AccountError::Service(Code::Busy))
    );
    assert_eq!(service.picture("orin_user"), Some((revision, old.clone())));
    assert_eq!(cache.load(revision).unwrap().map(|(png, _)| png), Some(old));
}

#[test]
fn integration_signing_out_deletes_the_cached_picture() {
    let (service, folder) = (FakeService::start(), tempfile::tempdir().unwrap());
    let cache = PictureCache::new(folder.path());
    let mut worker = signed_in(&service, &cache);
    worker.run_profile(ProfileJob::Upload(a_picture()));
    let revision = service.picture("orin_user").unwrap().0;
    assert!(cache.load(revision).unwrap().is_some());
    worker.run(Job::SignOut, &|| false);
    assert!(cache.load(revision).unwrap().is_none());
    assert_eq!(std::fs::read_dir(folder.path()).unwrap().count(), 0);
}

#[test]
fn integration_removing_the_picture_empties_the_cache() {
    let (service, folder) = (FakeService::start(), tempfile::tempdir().unwrap());
    let cache = PictureCache::new(folder.path());
    let mut worker = signed_in(&service, &cache);
    worker.run_profile(ProfileJob::Upload(a_picture()));
    assert_eq!(
        worker.run_profile(ProfileJob::Remove).answer,
        ProfileAnswer::Removed
    );
    assert_eq!(service.picture("orin_user"), None);
    assert_eq!(std::fs::read_dir(folder.path()).unwrap().count(), 0);
}

#[test]
fn integration_a_chosen_file_is_prepared_and_a_huge_one_refused_unread() {
    let folder = tempfile::tempdir().unwrap();
    let chosen = folder.path().join("chosen.png");
    std::fs::write(&chosen, png(500, 300)).unwrap();
    let service = FakeService::start();
    let mut worker = worker(&service, &PictureCache::new(folder.path()));
    let prepared = worker.run_profile(ProfileJob::Prepare(chosen)).answer;
    assert!(
        matches!(prepared, ProfileAnswer::Prepared(Ok(ref picture)) if picture.image.dimensions() == (256, 256))
    );
    let huge = folder.path().join("huge.png");
    std::fs::File::create(&huge)
        .unwrap()
        .set_len(picture::MAX_FILE + 1)
        .unwrap();
    let refused = worker.run_profile(ProfileJob::Prepare(huge)).answer;
    assert_eq!(
        refused,
        ProfileAnswer::Prepared(Err(orin_account::PictureError::FileTooLarge))
    );
    let missing = worker
        .run_profile(ProfileJob::Prepare(folder.path().join("gone.png")))
        .answer;
    assert_eq!(
        missing,
        ProfileAnswer::Prepared(Err(orin_account::PictureError::Unreadable))
    );
    assert_eq!(service.requests(), 0, "preparing sends nothing");
}

#[test]
fn integration_a_refused_token_in_a_profile_request_signs_out() {
    let (service, folder) = (FakeService::start(), tempfile::tempdir().unwrap());
    let cache = PictureCache::new(folder.path());
    let mut worker = signed_in(&service, &cache);
    service.end_sessions();
    let refused = worker
        .run_profile(ProfileJob::Rename(Some("Ran".into())))
        .answer;
    assert_eq!(
        refused,
        ProfileAnswer::Failed(AccountError::Service(Code::InvalidToken))
    );
    assert_eq!(
        worker.run_profile(ProfileJob::Remove).answer,
        ProfileAnswer::NoToken
    );
}
