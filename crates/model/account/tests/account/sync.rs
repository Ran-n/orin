// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/30 03:59:35.578862
//+ Revised: 	2026/11/30 03:59:35.578862
// -----------------------------------------------------------------------------

//! Two computers syncing through the stand-in, each with its own settings: the first fills an
//! empty account, the second takes its preferences (keeping its own for "Keep this computer's
//! instead"), changes on both merge, a stale save is merged and saved again, a newer Orin's field
//! survives, and deleting empties the account. Offline answers come back as failures to retry.

use super::{PASSWORD, credentials};
use orin_account::{
    AccountClient, AccountError, Job, SyncJob, SyncStatus, Syncer, Worker,
    preferences::System,
    testing::{FakeService, Fault},
};
use orin_credentials::memory::MemoryStore;
use orin_settings::{LayoutKind, Theme, WorkspaceSettings};
use serde_json::json;
use std::{sync::Arc, time::Instant};

/// One computer: its worker, its settings and its sync.
struct Computer {
    worker: Worker,
    settings: WorkspaceSettings,
    syncer: Syncer,
}

impl Computer {
    fn signed_in(service: &FakeService, theme: Theme) -> Self {
        let store = Arc::new(MemoryStore::default());
        let mut worker = Worker::new(AccountClient::new(&service.endpoint()), store);
        worker.run(Job::SignIn(credentials("orin_user", PASSWORD)), &|| false);
        let mut settings = WorkspaceSettings::default();
        settings.appearance.theme = theme;
        settings.account.username = Some("orin_user".into());
        let syncer = Syncer::new(&settings, System::Windows);
        Self {
            worker,
            settings,
            syncer,
        }
    }

    /// Run `job` and every request its answers call for.
    fn settle(&mut self, job: Option<SyncJob>) {
        let mut next = job;
        while let Some(job) = next {
            let answer = self.worker.run_sync(job);
            next = self
                .syncer
                .answered(answer, &mut self.settings, Instant::now());
        }
    }

    fn start(&mut self) {
        let job = self.syncer.start(&self.settings, Instant::now());
        self.settle(job);
    }

    /// Change the settings and send at once, as the debounce would 3 s later.
    fn change(&mut self, change: impl FnOnce(&mut WorkspaceSettings)) {
        change(&mut self.settings);
        assert!(self.syncer.changed(&self.settings, Instant::now()));
        let job = self.syncer.last_send(&self.settings);
        self.settle(job);
    }
}

fn two_computers() -> (FakeService, Computer, Computer) {
    let service = FakeService::start();
    service.add_account("orin_user", PASSWORD);
    let first = Computer::signed_in(&service, Theme::Light);
    let second = Computer::signed_in(&service, Theme::Dark);
    (service, first, second)
}

#[test]
fn integration_the_first_computer_fills_the_account_and_the_second_takes_it() {
    let (service, mut first, mut second) = two_computers();
    first.start();
    let (revision, document) = service.preferences("orin_user");
    assert_eq!(
        (revision, &document.unwrap()["theme"]),
        (1, &json!("light"))
    );
    second.start();
    assert_eq!(second.settings.appearance.theme, Theme::Light);
    assert_eq!(second.syncer.status(), &SyncStatus::Synced);
    let job = second
        .syncer
        .keep_this_computers(&mut second.settings, Instant::now());
    second.settle(job);
    assert_eq!(
        service.preferences("orin_user").1.unwrap()["theme"],
        json!("dark")
    );
}

#[test]
fn integration_changes_on_two_computers_merge_through_a_stale_save() {
    let (service, mut first, mut second) = two_computers();
    first.start();
    second.start();
    first.change(|settings| settings.layout.kind = LayoutKind::Workbench);
    // The second hasn't fetched since: its save is stale, merged, and saved again.
    second.change(|settings| settings.appearance.text_size = 15.0);
    let (revision, document) = service.preferences("orin_user");
    let document = document.unwrap();
    assert_eq!(revision, 3);
    assert_eq!(
        (&document["layout"], &document["text_size"]),
        (&json!("workbench"), &json!(15.0))
    );
    assert_eq!(second.settings.layout.kind, LayoutKind::Workbench);
    first.start();
    assert_eq!(first.settings.appearance.text_size, 15.0);
}

#[test]
fn integration_a_newer_orins_field_survives_and_a_newer_schema_pauses() {
    let (service, mut first, _) = two_computers();
    service.set_preferences(
        "orin_user",
        json!({"schema": 1, "theme": "dark", "future": [1]}),
    );
    first.start();
    first.change(|settings| settings.markdown_preview = !settings.markdown_preview);
    assert_eq!(
        service.preferences("orin_user").1.unwrap()["future"],
        json!([1])
    );
    service.set_preferences("orin_user", json!({"schema": 2, "theme": "light"}));
    first.start();
    assert_eq!(first.syncer.status(), &SyncStatus::Paused);
    assert_eq!(first.settings.appearance.theme, Theme::Dark);
}

#[test]
fn integration_offline_is_a_failure_to_retry_and_delete_empties_the_account() {
    let (service, mut first, _) = two_computers();
    service.fail(
        "GET /v1/preferences",
        Fault::Answer {
            status: 503,
            code: "unavailable",
            retry_after: None,
        },
    );
    first.start();
    assert!(matches!(
        first.syncer.status(),
        SyncStatus::Failed(AccountError::Service(_))
    ));
    assert!(first.syncer.next_wake().is_some());
    service.heal("GET /v1/preferences");
    let job = first.syncer.retry_now(&first.settings, Instant::now());
    first.settle(job);
    assert_eq!(first.syncer.status(), &SyncStatus::Synced);
    let job = first.syncer.delete(&mut first.settings);
    first.settle(Some(job));
    assert_eq!(service.preferences("orin_user").1, None);
    assert!(!first.settings.account.sync);
}

#[test]
fn integration_an_answer_cut_off_reads_as_offline() {
    let (service, mut first, _) = two_computers();
    service.fail("GET /v1/preferences", Fault::CutOff);
    first.start();
    assert_eq!(first.syncer.status(), &SyncStatus::Offline);
}
