/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/17 12:23:29.858577
+ Revised: 	2026/12/27 05:07:07.123006
*/

//! The update bar as a component: what its events do to its own state, the shared state, and
//! what it asks of the window around it.

use super::{
    AutomaticChecks, CheckKind, CheckedUpdate, FIRST_CHECK, UpdateBar, UpdateBarEvent, UpdateThread,
};
use crate::shared::Shared;
use gpui::{AppContext, Entity, TestAppContext};
use orin_settings::WorkspaceSettings;
use orin_update::{
    check::UpdateStatus,
    error::NetworkFault,
    release::{Asset, Release, UpdateError},
};
use semver::Version;
use std::{cell::RefCell, path::PathBuf, rc::Rc, time::Duration};

fn asset(name: &str) -> Asset {
    Asset {
        name: name.into(),
        url: format!("https://example.test/{name}"),
    }
}

fn no_route() -> UpdateError {
    UpdateError::Network(NetworkFault::NotConnected)
}

pub(super) fn available(version: &str) -> UpdateStatus {
    UpdateStatus::Available {
        release: Release {
            version: Version::parse(version).unwrap(),
            page: "https://example.test/release".into(),
            assets: vec![],
        },
        asset: asset("orin"),
        checksum: asset("orin.b3"),
        signature: asset("orin.minisig"),
    }
}

/// The answer of a check the timer started.
pub(super) fn automatic(status: UpdateStatus, at: u64) -> CheckedUpdate {
    CheckedUpdate {
        kind: CheckKind::Automatic,
        status,
        at,
    }
}

/// The answer of a check asked for with Check now.
fn manual(status: UpdateStatus, at: u64) -> CheckedUpdate {
    CheckedUpdate {
        kind: CheckKind::Manual,
        status,
        at,
    }
}

/// A bar over fresh shared state, and every event it emits.
fn bar(
    cx: &mut TestAppContext,
) -> (
    Entity<UpdateBar>,
    Entity<Shared>,
    Rc<RefCell<Vec<UpdateBarEvent>>>,
) {
    bar_checking(AutomaticChecks::Never, cx)
}

/// As [`bar`], with automatic checks. Without a release target one asks nobody, and says so.
fn bar_checking(
    automatic_checks: AutomaticChecks,
    cx: &mut TestAppContext,
) -> (
    Entity<UpdateBar>,
    Entity<Shared>,
    Rc<RefCell<Vec<UpdateBarEvent>>>,
) {
    let shared = cx.new(|_| Shared::new(WorkspaceSettings::default(), None));
    let (sender, _receiver) = crate::events::channel();
    let bar =
        cx.new(|_| UpdateBar::new(automatic_checks, shared.clone(), Default::default(), sender));
    let events = Rc::new(RefCell::new(Vec::new()));
    let output = events.clone();
    cx.update(|cx| {
        cx.subscribe(&bar, move |_, event, _| output.borrow_mut().push(*event))
            .detach()
    });
    (bar, shared, events)
}

#[gpui::test]
fn component_an_installed_update_asks_the_window_to_restart(cx: &mut TestAppContext) {
    let (bar, _, events) = bar(cx);
    bar.update(cx, |bar, cx| {
        bar.state.downloading = Some(super::Downloading {
            version: Version::new(9, 0, 0),
            page: String::new(),
            read: 0,
            total: None,
        });
        bar.update_installed(Ok((Version::new(9, 0, 0), PathBuf::from("orin-new"))), cx);
    });
    cx.run_until_parked();
    assert_eq!(*events.borrow(), [UpdateBarEvent::Installed]);
    bar.read_with(cx, |bar, _| {
        assert!(bar.visible(), "the installed banner shows")
    });
    bar.update(cx, UpdateBar::restart_into_update);
    cx.run_until_parked();
    assert_eq!(
        *events.borrow(),
        [UpdateBarEvent::Installed, UpdateBarEvent::RestartRequested]
    );
    bar.read_with(cx, |bar, _| {
        assert_eq!(
            bar.state.relaunch_after_quit,
            Some(PathBuf::from("orin-new"))
        );
    });
}

#[gpui::test]
fn component_a_failed_install_shows_its_reason_and_asks_nothing(cx: &mut TestAppContext) {
    let (bar, shared, events) = bar(cx);
    bar.update(cx, |bar, cx| {
        bar.state.downloading = Some(super::Downloading {
            version: Version::new(9, 0, 0),
            page: "https://example.test/release".into(),
            read: 0,
            total: None,
        });
        bar.update_installed(Err(UpdateError::Checksum), cx);
    });
    cx.run_until_parked();
    assert!(events.borrow().is_empty());
    shared.read_with(cx, |shared, _| {
        let error = shared.error.as_deref().unwrap_or_default();
        assert!(error.contains("didn't match its checksum"), "{error}");
    });
}

#[gpui::test]
fn regression_an_install_that_ended_is_not_still_being_installed(cx: &mut TestAppContext) {
    // Every restart into the new version logged that it quit in the middle of the install.
    let (bar, _, _) = bar(cx);
    for result in [
        Ok((Version::new(9, 0, 0), PathBuf::from("orin-new"))),
        Err(UpdateError::Checksum),
    ] {
        bar.update(cx, |bar, cx| {
            bar.state.downloading = Some(super::Downloading {
                version: Version::new(9, 0, 0),
                page: String::new(),
                read: 0,
                total: None,
            });
            assert!(bar.state.cancel.begin_install());
            bar.update_installed(result, cx);
            assert!(bar.state.cancel.possible());
        });
    }
}

#[gpui::test]
fn component_a_restart_without_an_installed_update_does_nothing(cx: &mut TestAppContext) {
    let (bar, _, events) = bar(cx);
    bar.update(cx, UpdateBar::restart_into_update);
    cx.run_until_parked();
    assert!(events.borrow().is_empty());
}

#[gpui::test]
fn component_skipping_an_offer_is_remembered_in_the_shared_settings(cx: &mut TestAppContext) {
    let (bar, shared, _) = bar(cx);
    bar.update(cx, |bar, cx| {
        bar.update_checked(automatic(available("9.1.0"), 7), cx)
    });
    bar.read_with(cx, |bar, _| assert!(bar.visible()));
    bar.update(cx, UpdateBar::skip_update);
    bar.read_with(cx, |bar, _| {
        assert!(!bar.visible(), "a skipped version hides the banner")
    });
    shared.read_with(cx, |shared, _| {
        assert_eq!(
            shared.settings.updates.skipped_version.as_deref(),
            Some("9.1.0")
        );
        assert_eq!(shared.settings.updates.last_check, Some(7));
        assert!(shared.dirty.is_some(), "the shell saves the change");
    });
}

#[gpui::test]
fn component_dismissing_hides_the_banner_until_another_version_is_offered(cx: &mut TestAppContext) {
    let (bar, _, _) = bar(cx);
    bar.update(cx, |bar, cx| {
        bar.update_checked(automatic(available("9.1.0"), 7), cx)
    });
    bar.update(cx, UpdateBar::dismiss_update);
    bar.read_with(cx, |bar, _| assert!(!bar.visible()));
    bar.update(cx, |bar, cx| {
        bar.update_checked(automatic(available("9.1.0"), 8), cx)
    });
    bar.read_with(cx, |bar, _| {
        assert!(!bar.visible(), "the same offer stays hidden")
    });
    bar.update(cx, |bar, cx| {
        bar.update_checked(automatic(available("9.2.0"), 9), cx)
    });
    bar.read_with(cx, |bar, _| {
        assert!(bar.visible(), "a newer offer shows again")
    });
}

#[gpui::test]
fn component_a_manual_check_that_fails_shows_the_failure(cx: &mut TestAppContext) {
    let (bar, shared, _) = bar(cx);
    let failed = UpdateStatus::Failed(vec![("GitHub", no_route())]);
    bar.update(cx, |bar, cx| bar.update_checked(manual(failed, 7), cx));
    shared.read_with(cx, |shared, _| {
        assert!(
            shared.error.is_some(),
            "a check asked for by hand reports its failure"
        );
        assert_eq!(
            shared.settings.updates.last_check, None,
            "a failure is not a check"
        );
    });
}

#[gpui::test]
fn component_shutdown_cancels_the_download_and_takes_its_thread(cx: &mut TestAppContext) {
    let (bar, _, _) = bar(cx);
    let thread = std::thread::spawn(|| {});
    let taken = bar.update(cx, |bar, _| {
        bar.state.download_thread = Some(thread);
        bar.stop_for_shutdown()
    });
    let Some(UpdateThread::Stopping(thread)) = taken else {
        panic!("a download is stopped: {taken:?}");
    };
    assert!(thread.join().is_ok());
    bar.read_with(cx, |bar, _| {
        assert!(bar.state.cancel.requested());
        assert!(bar.state.download_thread.is_none());
    });
}

#[gpui::test]
fn regression_shutdown_hands_over_an_install_as_one_to_wait_for(cx: &mut TestAppContext) {
    // An install was waited for no longer than a download, and cut off it could leave no program.
    let (bar, _, _) = bar(cx);
    let thread = std::thread::spawn(|| {});
    let taken = bar.update(cx, |bar, _| {
        bar.state.download_thread = Some(thread);
        assert!(bar.state.cancel.begin_install());
        bar.stop_for_shutdown()
    });
    let Some(UpdateThread::Installing(thread)) = taken else {
        panic!("an install is waited for: {taken:?}");
    };
    assert!(thread.join().is_ok());
}

#[gpui::test]
fn regression_a_cancel_once_the_update_is_being_installed_is_refused(cx: &mut TestAppContext) {
    let (bar, _, _) = bar(cx);
    bar.update(cx, |bar, cx| {
        bar.state.downloading = Some(super::Downloading {
            version: Version::new(9, 0, 0),
            page: String::new(),
            read: 0,
            total: None,
        });
        // What the download thread does just before it replaces the program.
        assert!(bar.state.cancel.begin_install());
        bar.cancel_update(cx);
        assert!(!bar.state.cancel.requested(), "too late to cancel");
        assert!(!bar.state.cancel.possible(), "so Cancel is dimmed");
    });
}

#[gpui::test]
fn component_a_cancelled_download_shows_no_error_and_can_start_again(cx: &mut TestAppContext) {
    let (bar, shared, events) = bar(cx);
    bar.update(cx, |bar, cx| {
        bar.state.downloading = Some(super::Downloading {
            version: Version::new(9, 0, 0),
            page: String::new(),
            read: 0,
            total: None,
        });
        bar.cancel_update(cx);
        assert!(!bar.state.cancel.begin_install(), "nothing is installed");
        bar.update_installed(Err(UpdateError::Cancelled), cx);
        assert!(bar.state.downloading.is_none());
    });
    cx.run_until_parked();
    assert!(events.borrow().is_empty());
    shared.read_with(cx, |shared, _| assert!(shared.error.is_none()));
}

#[gpui::test]
fn regression_a_version_skipped_while_a_check_runs_is_not_offered_by_it(cx: &mut TestAppContext) {
    let (bar, _, _) = bar(cx);
    bar.update(cx, |bar, cx| {
        bar.update_checked(automatic(available("9.1.0"), 7), cx);
        // A check that started before the skip still reports the version as available.
        bar.skip_update(cx);
        bar.update_checked(automatic(available("9.1.0"), 8), cx);
    });
    bar.read_with(cx, |bar, _| {
        assert!(!bar.visible(), "the banner stays hidden");
        let skipped = UpdateStatus::Skipped(Version::new(9, 1, 0));
        assert_eq!(bar.state.status, Some(skipped));
    });
}

#[gpui::test]
fn regression_a_check_that_finishes_after_orin_quits_changes_nothing(cx: &mut TestAppContext) {
    // Its time was written after the final save's copy, and a failure took the banner.
    let (bar, shared, _) = bar(cx);
    shared.update(cx, |shared, _| shared.closing = true);
    bar.update(cx, |bar, cx| {
        bar.update_checked(automatic(available("9.1.0"), 7), cx)
    });
    bar.read_with(cx, |bar, _| assert!(!bar.visible()));
    shared.read_with(cx, |shared, _| {
        assert_eq!(shared.settings.updates.last_check, None);
        assert!(shared.dirty.is_none());
    });
}

#[gpui::test]
fn component_a_newer_orins_data_brings_back_a_skipped_version(cx: &mut TestAppContext) {
    let (bar, _, _) = bar(cx);
    bar.update(cx, |bar, cx| {
        bar.update_checked(automatic(available("9.1.0"), 7), cx);
        bar.skip_update(cx);
        bar.newer_data_met(cx);
        bar.update_checked(automatic(available("9.1.0"), 8), cx);
    });
    bar.read_with(cx, |bar, _| {
        assert!(bar.visible(), "only the update can read that data")
    });
}

#[gpui::test]
fn component_a_newer_orins_data_brings_back_a_hidden_offer(cx: &mut TestAppContext) {
    let (bar, _, _) = bar(cx);
    bar.update(cx, |bar, cx| {
        bar.update_checked(automatic(available("9.1.0"), 7), cx);
        bar.dismiss_update(cx);
        bar.newer_data_met(cx);
    });
    bar.read_with(cx, |bar, _| {
        assert!(bar.visible(), "shown before a new check")
    });
}

#[gpui::test]
fn component_a_check_that_fails_over_newer_data_is_quiet_and_soon_made_again(
    cx: &mut TestAppContext,
) {
    let (bar, shared, _) = bar(cx);
    let failed = || automatic(UpdateStatus::Failed(vec![("GitHub", no_route())]), 7);
    bar.update(cx, |bar, cx| {
        bar.newer_data_met(cx);
        let waits = [(); 3].map(|()| bar.interval_after(&failed()).as_secs() / 60);
        assert_eq!(waits, [1, 2, 4]);
        // One already on its way left the skipped version out.
        let skipped = automatic(UpdateStatus::Skipped(Version::new(9, 1, 0)), 8);
        assert!(bar.interval_after(&skipped).is_zero());
        assert_eq!(bar.interval_after(&failed()).as_secs(), 60, "counted anew");
        bar.update_checked(failed(), cx);
    });
    shared.read_with(cx, |shared, _| {
        assert!(shared.error.is_none(), "the data's own message stays");
    });
}

/// Whether a check ran once `seconds` more had passed.
fn checked_after(bar: &Entity<UpdateBar>, seconds: u64, cx: &mut TestAppContext) -> bool {
    cx.run_until_parked();
    cx.executor().advance_clock(Duration::from_secs(seconds));
    cx.run_until_parked();
    bar.read_with(cx, |bar, _| bar.state.status.is_some())
}

#[gpui::test]
fn component_every_start_checks_after_two_seconds_whenever_the_last_check_was(
    cx: &mut TestAppContext,
) {
    let (bar, shared, _) = bar_checking(AutomaticChecks::AsSet, cx);
    shared.update(cx, |shared, _| {
        shared.settings.updates.last_check = Some(super::now());
    });
    bar.update(cx, |bar, cx| bar.schedule_update_check(FIRST_CHECK, cx));
    assert!(!checked_after(&bar, 1, cx));
    assert!(checked_after(&bar, 1, cx));
}

#[gpui::test]
fn component_a_newer_orins_data_is_checked_for_with_automatic_checks_off(cx: &mut TestAppContext) {
    let (bar, shared, _) = bar_checking(AutomaticChecks::AsSet, cx);
    shared.update(cx, |shared, _| {
        shared.settings.updates.check_automatically = false;
    });
    bar.update(cx, |bar, cx| bar.schedule_update_check(FIRST_CHECK, cx));
    assert!(!checked_after(&bar, 3, cx), "turned off");
    bar.update(cx, UpdateBar::newer_data_met);
    assert!(checked_after(&bar, 0, cx));
}
