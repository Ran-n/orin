/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/10 00:31:18.434749
+ Revised: 	2026/12/27 03:53:53.356734
*/

//! The worker's guard for requests routed to the wrong handler: they fail, and the sign-in is kept.

use super::{Answer, Job, TOKEN_KEY, Worker};
use crate::{AccountError, client::AccountClient, endpoint::Endpoint};
use orin_credentials::{CredentialStore, memory::MemoryStore};
use orin_http::Https;
use std::sync::Arc;

#[test]
fn unit_a_request_routed_to_the_wrong_handler_fails_and_keeps_the_sign_in() {
    let store = Arc::new(MemoryStore::default());
    store.write(TOKEN_KEY, "a-saved-token").unwrap();
    let endpoint = Endpoint::at("http://127.0.0.1:9", Https::Optional);
    let shared: Arc<dyn CredentialStore> = store.clone();
    let mut worker = Worker::new(AccountClient::patient(&endpoint), shared);
    assert_eq!(
        worker.with_token(Job::SignOut),
        Answer::Failed(AccountError::Unreadable)
    );
    assert_eq!(
        store.read(TOKEN_KEY).unwrap().as_deref(),
        Some("a-saved-token")
    );
}
