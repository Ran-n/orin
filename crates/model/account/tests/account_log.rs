// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/29 23:27:59.806047
//+ Revised: 	2026/11/30 03:59:39.462853
// -----------------------------------------------------------------------------

//! The account log holds no username, password, token, recovery code, display name or picture path. A test program of its own:
//! the log is captured on this thread, and tracing decides once per call site whether anyone
//! listens, so another test logging first on another thread could hide it.

use orin_account::{
    AccountClient, Job, ProfileJob, Secret, SyncJob, Worker,
    testing::FakeService,
    wire::{Credentials, Recovery},
};
use orin_credentials::memory::MemoryStore;
use std::sync::Arc;

const PASSWORD: &str = "correct horse battery";

fn credentials(username: &str, password: &str) -> Credentials {
    Credentials {
        username: username.into(),
        password: Secret::new(password),
        device_name: "Test computer".into(),
    }
}

fn recovery(username: &str, code: &str) -> Recovery {
    Recovery {
        username: username.into(),
        recovery_code: Secret::new(code),
        new_password: Secret::new("the new password"),
        device_name: "Test computer".into(),
    }
}

fn worker(service: &FakeService, store: &Arc<MemoryStore>) -> Worker {
    Worker::new(AccountClient::new(&service.endpoint()), store.clone())
}

fn run(worker: &mut Worker, job: Job) {
    worker.run(job, &|| false);
}

#[test]
fn integration_the_log_holds_no_username_password_token_or_code() {
    let (service, store) = (FakeService::start(), Arc::new(MemoryStore::default()));
    let code = service.add_account("secret_name", PASSWORD);
    let log = orin_process::testing::logged(|| {
        let mut worker = worker(&service, &store);
        run(
            &mut worker,
            Job::SignIn(credentials("secret_name", "wrong password here")),
        );
        run(&mut worker, Job::Recover(recovery("secret_name", &code)));
        run(&mut worker, Job::Sessions);
        worker.run_profile(ProfileJob::Rename(Some("Secret Display Name".into())));
        worker.run_profile(ProfileJob::Prepare("C:/secret_folder/face.png".into()));
        let document = serde_json::json!({"agent_options": {"claude": {"model": "secret_model"}}});
        worker.run_sync(SyncJob::Save {
            revision: 0,
            document,
        });
        worker.run_sync(SyncJob::Fetch);
        worker.run_sync(SyncJob::Delete);
        run(&mut worker, Job::SignOut);
    });
    assert!(
        log.contains("orin::account") && log.contains("save_preferences"),
        "the requests were logged: {log}"
    );
    for secret in [
        "secret_name",
        "wrong password",
        "the new password",
        "stand-in-token",
        "Secret Display Name",
        "secret_folder",
        "secret_model",
        &code,
    ] {
        assert!(!log.contains(secret), "the log holds {secret}: {log}");
    }
}
