/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/10 00:31:17.561551
+ Revised: 	2026/12/27 03:53:53.541647
*/

//! The worker's fetch of the picture: nothing to show empties the cache, a cached copy costs no
//! request, a 304 keeps the picture drawn, a refusal is said, a picture the service no longer has
//! is dropped from the cache, and an answer that isn't a picture is unreadable.

use super::picture_setup::{GET_PICTURE, fetch_setup, picture_bytes, plain, sign_in, signed_in};
use super::replay::png;
use orin_account::{
    AccountClient, AccountError, Code, Endpoint, ProfileAnswer, ProfileJob, Worker,
    testing::{
        FakeService, Fault,
        server::{Delivery, Reply, Server},
    },
    worker::TOKEN_KEY,
};
use orin_credentials::{CredentialStore, memory::MemoryStore};
use orin_http::Https;
use std::sync::Arc;

#[test]
fn integration_a_fetch_with_nothing_to_show_empties_the_cache() {
    let (service, root) = (FakeService::start(), tempfile::tempdir().unwrap());
    let mut worker = signed_in(&service, root.path());
    let stale = root.path().join("picture-9.png");
    std::fs::write(&stale, png(256, 256)).unwrap();
    let outcome = worker.run_profile(ProfileJob::Fetch {
        revision: None,
        shown: Some(3),
    });
    assert_eq!(outcome.answer, ProfileAnswer::Picture(None));
    assert!(!stale.exists(), "the kept picture is deleted");
}

#[test]
fn integration_a_cached_picture_costs_no_request() {
    let (service, root) = (FakeService::start(), tempfile::tempdir().unwrap());
    let mut worker = signed_in(&service, root.path());
    worker.run_profile(ProfileJob::Upload(picture_bytes()));
    let revision = service.picture("orin_user").unwrap().0;
    let before = service.requests();
    let outcome = worker.run_profile(ProfileJob::Fetch {
        revision: Some(revision),
        shown: None,
    });
    assert!(matches!(outcome.answer, ProfileAnswer::Picture(Some(_))));
    assert_eq!(service.requests(), before, "the cache answered");
}

#[test]
fn integration_a_304_for_the_picture_already_drawn_is_unchanged() {
    let (service, root) = (FakeService::start(), tempfile::tempdir().unwrap());
    let (revision, mut worker) = fetch_setup(&service, root.path());
    let outcome = worker.run_profile(ProfileJob::Fetch {
        revision: Some(revision),
        shown: Some(revision),
    });
    assert_eq!(outcome.answer, ProfileAnswer::Unchanged);
}

#[test]
fn integration_a_fetch_the_service_refuses_is_said_with_its_error() {
    let (service, root) = (FakeService::start(), tempfile::tempdir().unwrap());
    let (revision, mut worker) = fetch_setup(&service, root.path());
    service.fail(
        GET_PICTURE,
        Fault::Answer {
            status: 503,
            code: "busy",
            retry_after: None,
        },
    );
    let outcome = worker.run_profile(ProfileJob::Fetch {
        revision: Some(revision),
        shown: None,
    });
    assert_eq!(
        outcome.answer,
        ProfileAnswer::Failed(AccountError::Service(Code::Busy))
    );
}

#[test]
fn integration_a_picture_the_service_no_longer_has_is_dropped_from_the_cache() {
    let (service, root) = (FakeService::start(), tempfile::tempdir().unwrap());
    let mut worker = signed_in(&service, root.path());
    worker.run_profile(ProfileJob::Upload(picture_bytes()));
    let kept = service.picture("orin_user").unwrap().0;
    let mut other = plain(&service, None);
    sign_in(&mut other);
    other.run_profile(ProfileJob::Remove);
    let outcome = worker.run_profile(ProfileJob::Fetch {
        revision: Some(kept + 1),
        shown: None,
    });
    assert_eq!(outcome.answer, ProfileAnswer::Picture(None));
    assert!(!root.path().join(format!("picture-{kept}.png")).exists());
}

/// A service that answers every request with a 200 whose body isn't a picture.
fn garbled_service() -> Server {
    Server::start(Arc::new(|_| Reply {
        status: 200,
        headers: vec![("ETag".into(), "\"4\"".into())],
        body: b"not a png at all".to_vec(),
        delivery: Delivery::Whole,
    }))
}

#[test]
fn integration_a_fetched_answer_that_is_not_a_picture_is_unreadable() {
    let server = garbled_service();
    let store = Arc::new(MemoryStore::default());
    store.write(TOKEN_KEY, "a-saved-token").unwrap();
    let endpoint = Endpoint::at(server.url(), Https::Optional);
    let store: Arc<dyn CredentialStore> = store;
    let mut worker = Worker::new(AccountClient::patient(&endpoint), store);
    let outcome = worker.run_profile(ProfileJob::Fetch {
        revision: Some(4),
        shown: None,
    });
    assert_eq!(
        outcome.answer,
        ProfileAnswer::Failed(AccountError::Unreadable)
    );
}
