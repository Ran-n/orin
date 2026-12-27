/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/10 00:31:17.669422
+ Revised: 	2026/12/27 03:53:53.894116
*/

//! The worker's account requests on their refusal and failure paths: a taken name, a wrong recovery
//! code, other devices signed out, a password changed, a cancelled registration whose undo fails,
//! and a credential store that can't be read or deleted from.

use super::{NEW_PASSWORD, PASSWORD, credentials, recovery};
use orin_account::{
    AccountClient, AccountError, Answer, Call, Code, Endpoint, Job, Keeping, Notice, Secret,
    Worker,
    testing::{FakeService, Fault},
    wire::PasswordChange,
    worker::TOKEN_KEY,
};
use orin_credentials::{
    CredentialStore,
    memory::{Availability, MemoryStore},
};
use orin_http::Https;
use std::sync::Arc;

fn worker(service: &FakeService, store: &Arc<MemoryStore>) -> Worker {
    let store: Arc<dyn CredentialStore> = store.clone();
    Worker::new(AccountClient::patient(&service.endpoint()), store)
}

fn run(worker: &mut Worker, job: Job) -> orin_account::Outcome {
    worker.run(job, &|| false)
}

fn signed_in(service: &FakeService, store: &Arc<MemoryStore>) -> Worker {
    let mut worker = worker(service, store);
    run(&mut worker, Job::SignIn(credentials("orin_user", PASSWORD)));
    worker
}

#[test]
fn integration_a_taken_username_is_refused_and_no_sign_in_is_kept() {
    let (service, store) = (FakeService::start(), Arc::new(MemoryStore::default()));
    service.add_account("orin_user", PASSWORD);
    let outcome = run(
        &mut worker(&service, &store),
        Job::Register(credentials("orin_user", PASSWORD)),
    );
    assert_eq!(
        outcome.answer,
        Answer::Failed(AccountError::Service(Code::UsernameTaken))
    );
    assert_eq!(outcome.keeping, None);
    assert_eq!(store.read(TOKEN_KEY), Ok(None));
}

#[test]
fn integration_a_wrong_recovery_code_is_refused_and_the_notice_says_so() {
    let (service, store) = (FakeService::start(), Arc::new(MemoryStore::default()));
    service.add_account("orin_user", PASSWORD);
    let outcome = run(
        &mut worker(&service, &store),
        Job::Recover(recovery("orin_user", "WRONG-CODE")),
    );
    let Answer::Failed(error) = outcome.answer.clone() else {
        panic!("refused: {:?}", outcome.answer);
    };
    assert_eq!(outcome.keeping, None);
    let notice = Notice::Failed {
        call: Call::Recover,
        error,
    };
    assert_eq!(notice.sentence(), "The username or recovery code is wrong.");
    assert_eq!(store.read(TOKEN_KEY), Ok(None));
}

#[test]
fn integration_signing_out_other_devices_leaves_only_this_one() {
    let (service, store) = (FakeService::start(), Arc::new(MemoryStore::default()));
    service.add_account("orin_user", PASSWORD);
    let mut worker = signed_in(&service, &store);
    service.add_session("orin_user", "Laptop");
    assert_eq!(service.sessions_of("orin_user"), 2);
    assert_eq!(
        run(&mut worker, Job::SignOutOthers).answer,
        Answer::OthersSignedOut
    );
    assert_eq!(service.sessions_of("orin_user"), 1);
}

#[test]
fn integration_a_changed_password_is_the_one_that_signs_in_next() {
    let (service, store) = (FakeService::start(), Arc::new(MemoryStore::default()));
    service.add_account("orin_user", PASSWORD);
    let mut signed = signed_in(&service, &store);
    let change = PasswordChange {
        current_password: Secret::new(PASSWORD),
        new_password: Secret::new(NEW_PASSWORD),
    };
    assert_eq!(
        run(&mut signed, Job::ChangePassword(change)).answer,
        Answer::PasswordChanged
    );
    let mut other = worker(&service, &Arc::new(MemoryStore::default()));
    let old = run(&mut other, Job::SignIn(credentials("orin_user", PASSWORD)));
    assert_eq!(
        old.answer,
        Answer::Failed(AccountError::Service(Code::WrongCredentials))
    );
    let new = run(
        &mut other,
        Job::SignIn(credentials("orin_user", NEW_PASSWORD)),
    );
    assert!(matches!(new.answer, Answer::SignedIn(_)));
}

#[test]
fn integration_deleting_with_the_wrong_password_keeps_the_account_and_the_sign_in() {
    let (service, store) = (FakeService::start(), Arc::new(MemoryStore::default()));
    service.add_account("orin_user", PASSWORD);
    let mut worker = signed_in(&service, &store);
    let refused = run(&mut worker, Job::DeleteAccount(Secret::new("not it")));
    assert_eq!(
        refused.answer,
        Answer::Failed(AccountError::Service(Code::WrongCredentials))
    );
    assert!(service.has_account("orin_user"));
    assert!(store.read(TOKEN_KEY).unwrap().is_some());
}

#[test]
fn integration_a_cancelled_registration_whose_undo_fails_still_answers_cancelled() {
    let (service, store) = (FakeService::start(), Arc::new(MemoryStore::default()));
    service.fail(
        "DELETE /v1/account",
        Fault::Answer {
            status: 503,
            code: "busy",
            retry_after: None,
        },
    );
    let outcome =
        worker(&service, &store).run(Job::Register(credentials("orin_user", PASSWORD)), &|| true);
    assert_eq!(outcome.answer, Answer::Cancelled);
    assert_eq!(outcome.keeping, None);
    assert!(service.has_account("orin_user"), "the undo failed");
}

#[test]
fn integration_a_store_that_cannot_be_read_means_no_saved_sign_in() {
    let (service, store) = (
        FakeService::start(),
        Arc::new(MemoryStore::new(Availability::Unavailable)),
    );
    let outcome = run(&mut worker(&service, &store), Job::Check);
    assert_eq!(outcome.answer, Answer::NoToken);
    assert_eq!(service.requests(), 0, "nothing is asked without a token");
}

#[test]
fn integration_signing_out_with_a_store_that_cannot_delete_still_signs_out() {
    let store = Arc::new(MemoryStore::new(Availability::Unavailable));
    let gone = Endpoint::at("http://127.0.0.1:9", Https::Optional);
    let store_dyn: Arc<dyn CredentialStore> = store.clone();
    let mut worker = Worker::new(AccountClient::patient(&gone), store_dyn);
    assert_eq!(run(&mut worker, Job::SignOut).answer, Answer::SignedOut);
    assert_eq!(run(&mut worker, Job::SignOut).keeping, None);
}

#[test]
fn integration_a_kept_sign_in_is_reported_as_stored() {
    let (service, store) = (FakeService::start(), Arc::new(MemoryStore::default()));
    service.add_account("orin_user", PASSWORD);
    let outcome = run(
        &mut worker(&service, &store),
        Job::SignIn(credentials("orin_user", PASSWORD)),
    );
    assert_eq!(outcome.keeping, Some(Keeping::Stored));
}
