/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/29 23:27:59.270555
+ Revised: 	2026/12/27 03:53:53.405415
*/

//! The account client, worker and contract, through the public API, against local stand-ins of the
//! service: no test reaches a real one.

#[path = "account/card_profile.rs"]
mod card_profile;
#[path = "account/card_states.rs"]
mod card_states;
#[path = "account/client.rs"]
mod client;
#[path = "account/contract.rs"]
mod contract;
#[path = "account/contract_preferences.rs"]
mod contract_preferences;
#[path = "account/contract_profile.rs"]
mod contract_profile;
#[path = "account/document_compose.rs"]
mod document_compose;
#[path = "account/endpoint_paths.rs"]
mod endpoint_paths;
#[path = "account/faults.rs"]
mod faults;
#[path = "account/network.rs"]
mod network;
#[path = "account/picture_cache.rs"]
mod picture_cache;
#[path = "account/picture_fetch.rs"]
mod picture_fetch;
#[path = "account/picture_setup.rs"]
mod picture_setup;
#[path = "account/profile.rs"]
mod profile;
#[path = "account/replay.rs"]
mod replay;
#[path = "account/sync.rs"]
mod sync;
#[path = "account/sync_states.rs"]
mod sync_states;
#[path = "account/worker.rs"]
mod worker;
#[path = "account/worker_requests.rs"]
mod worker_requests;

use orin_account::{
    AccountClient, Secret,
    testing::FakeService,
    wire::{Credentials, Recovery},
};

pub const PASSWORD: &str = "correct horse battery";
pub const NEW_PASSWORD: &str = "the new password";

pub fn credentials(username: &str, password: &str) -> Credentials {
    Credentials {
        username: username.into(),
        password: Secret::new(password),
        device_name: "Test computer".into(),
    }
}

pub fn recovery(username: &str, code: &str) -> Recovery {
    Recovery {
        username: username.into(),
        recovery_code: Secret::new(code),
        new_password: Secret::new(NEW_PASSWORD),
        device_name: "Test computer".into(),
    }
}

/// A stand-in and a client of it.
pub fn service() -> (FakeService, AccountClient) {
    let service = FakeService::start();
    let client = AccountClient::patient(&service.endpoint());
    (service, client)
}
