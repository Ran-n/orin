// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/29 23:27:59.725480
//+ Revised: 	2026/11/29 23:27:59.725480
// -----------------------------------------------------------------------------

//! The worker: where it keeps the token, what it does when the store can't keep it, signing out
//! whatever the network does, a cancelled sign-in undone, and a log without secrets.

use super::{PASSWORD, credentials, recovery};
use orin_account::{
    AccountClient, AccountError, Answer, Code, Endpoint, Job, Keeping, Secret, Worker,
    testing::FakeService, worker::TOKEN_KEY,
};
use orin_credentials::{
    CredentialStore,
    memory::{Availability, MemoryStore},
};
use orin_http::Https;
use std::sync::Arc;

fn worker(service: &FakeService, store: &Arc<MemoryStore>) -> Worker {
    let store: Arc<dyn CredentialStore> = store.clone();
    Worker::new(AccountClient::new(&service.endpoint()), store)
}

fn run(worker: &mut Worker, job: Job) -> orin_account::Outcome {
    worker.run(job, &|| false)
}

#[test]
fn integration_a_new_account_s_token_is_kept_in_the_store() {
    let (service, store) = (FakeService::start(), Arc::new(MemoryStore::default()));
    let outcome = run(
        &mut worker(&service, &store),
        Job::Register(credentials("orin_user", PASSWORD)),
    );
    assert!(matches!(outcome.answer, Answer::WithCode { .. }));
    assert_eq!(outcome.keeping, Some(Keeping::Stored));
    assert!(store.read(TOKEN_KEY).unwrap().is_some());
    // A later run finds it there.
    let checked = run(&mut worker(&service, &store), Job::Check);
    assert!(
        matches!(checked.answer, Answer::Checked(ref account) if account.username == "orin_user")
    );
}

#[test]
fn integration_without_a_store_the_sign_in_lasts_for_this_run() {
    let service = FakeService::start();
    service.add_account("orin_user", PASSWORD);
    let store = Arc::new(MemoryStore::new(Availability::Unavailable));
    let mut worker = worker(&service, &store);
    let outcome = run(&mut worker, Job::SignIn(credentials("orin_user", PASSWORD)));
    assert_eq!(outcome.keeping, Some(Keeping::ThisRun));
    assert!(matches!(
        run(&mut worker, Job::Sessions).answer,
        Answer::Sessions(_)
    ));
}

#[test]
fn integration_signing_out_forgets_the_token_even_when_the_service_is_gone() {
    let store = Arc::new(MemoryStore::default());
    store.write(TOKEN_KEY, "a-saved-token").unwrap();
    let gone = Endpoint::at("http://127.0.0.1:9", Https::Optional);
    let mut worker = Worker::new(AccountClient::new(&gone), store.clone());
    assert_eq!(run(&mut worker, Job::SignOut).answer, Answer::SignedOut);
    assert_eq!(store.read(TOKEN_KEY), Ok(None));
}

#[test]
fn integration_without_a_saved_sign_in_nothing_is_asked() {
    let (service, store) = (FakeService::start(), Arc::new(MemoryStore::default()));
    assert_eq!(
        run(&mut worker(&service, &store), Job::Check).answer,
        Answer::NoToken
    );
    assert_eq!(service.requests(), 0);
}

#[test]
fn integration_a_refused_token_is_deleted() {
    let (service, store) = (FakeService::start(), Arc::new(MemoryStore::default()));
    let mut worker = worker(&service, &store);
    run(
        &mut worker,
        Job::Register(credentials("orin_user", PASSWORD)),
    );
    service.end_sessions();
    let answer = run(&mut worker, Job::Sessions).answer;
    assert_eq!(
        answer,
        Answer::Failed(AccountError::Service(Code::InvalidToken))
    );
    assert_eq!(store.read(TOKEN_KEY), Ok(None));
}

#[test]
fn integration_deleting_the_account_forgets_the_token() {
    let (service, store) = (FakeService::start(), Arc::new(MemoryStore::default()));
    let mut worker = worker(&service, &store);
    run(
        &mut worker,
        Job::Register(credentials("orin_user", PASSWORD)),
    );
    let deleted = run(&mut worker, Job::DeleteAccount(Secret::new(PASSWORD)));
    assert_eq!(deleted.answer, Answer::Deleted);
    assert!(!service.has_account("orin_user"));
    assert_eq!(store.read(TOKEN_KEY), Ok(None));
}

#[test]
fn integration_a_cancelled_sign_in_is_undone() {
    let (service, store) = (FakeService::start(), Arc::new(MemoryStore::default()));
    service.add_account("orin_user", PASSWORD);
    let mut worker = worker(&service, &store);
    let outcome = worker.run(Job::SignIn(credentials("orin_user", PASSWORD)), &|| true);
    assert_eq!(outcome.answer, Answer::Cancelled);
    assert_eq!(store.read(TOKEN_KEY), Ok(None));
    assert_eq!(service.sessions_of("orin_user"), 0);
}

#[test]
fn integration_a_cancelled_registration_deletes_the_account_again() {
    let (service, store) = (FakeService::start(), Arc::new(MemoryStore::default()));
    let mut worker = worker(&service, &store);
    let outcome = worker.run(Job::Register(credentials("orin_user", PASSWORD)), &|| true);
    assert_eq!(outcome.answer, Answer::Cancelled);
    assert!(!service.has_account("orin_user"));
}

#[test]
fn integration_a_cancelled_recovery_keeps_no_sign_in() {
    let (service, store) = (FakeService::start(), Arc::new(MemoryStore::default()));
    let code = service.add_account("orin_user", PASSWORD);
    let mut worker = worker(&service, &store);
    let outcome = worker.run(Job::Recover(recovery("orin_user", &code)), &|| true);
    assert_eq!(outcome.answer, Answer::Cancelled);
    assert_eq!(service.sessions_of("orin_user"), 0);
}
