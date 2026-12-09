// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/29 23:27:59.270555
//+ Revised: 	2026/11/30 03:59:39.385637
// -----------------------------------------------------------------------------

//! The account client, worker and contract, through the public API, against local stand-ins of the
//! service: no test reaches a real one.

#[path = "account/client.rs"]
mod client;
#[path = "account/contract.rs"]
mod contract;
#[path = "account/contract_preferences.rs"]
mod contract_preferences;
#[path = "account/contract_profile.rs"]
mod contract_profile;
#[path = "account/faults.rs"]
mod faults;
#[path = "account/network.rs"]
mod network;
#[path = "account/profile.rs"]
mod profile;
#[path = "account/replay.rs"]
mod replay;
#[path = "account/sync.rs"]
mod sync;
#[path = "account/worker.rs"]
mod worker;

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
    let client = AccountClient::new(&service.endpoint());
    (service, client)
}
