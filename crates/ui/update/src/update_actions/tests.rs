// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 12:25:46.307741
//+ Revised: 	2026/11/25 19:51:09.561232
// -----------------------------------------------------------------------------

//! Tests for the update schedule, banner state and progress text.

use super::UpdateBar;
use super::*;
use orin_update::release::UpdateError;

#[test]
fn unit_first_check_waits_a_minute_and_then_a_day() {
    let now = 1_000_000;
    assert_eq!(next_check_delay(None, now), FIRST_CHECK);
    assert_eq!(
        next_check_delay(Some(now - 3_600), now),
        Duration::from_secs(23 * 3_600)
    );
    assert_eq!(next_check_delay(Some(now - 2 * 86_400), now), FIRST_CHECK);
    assert_eq!(next_check_delay(Some(now - 86_400 + 10), now), FIRST_CHECK);
}

#[test]
fn regression_a_last_check_in_the_future_waits_one_interval_and_never_overflows() {
    let now = 1_000_000;
    assert_eq!(
        next_check_delay(Some(now + 7 * 86_400), now),
        CHECK_INTERVAL
    );
    assert_eq!(next_check_delay(Some(u64::MAX), now), CHECK_INTERVAL);
    assert_eq!(next_check_delay(Some(0), u64::MAX), FIRST_CHECK);
}

#[test]
fn unit_download_text_shows_percent_or_size() {
    let mut downloading = Downloading {
        version: Version::new(0, 3, 0),
        page: String::new(),
        read: 42,
        total: Some(100),
    };
    assert_eq!(
        UpdateBar::download_text(&downloading),
        "Downloading Orin 0.3.0… 42 %"
    );
    downloading.total = None;
    downloading.read = 3 * 1_048_576;
    assert_eq!(
        UpdateBar::download_text(&downloading),
        "Downloading Orin 0.3.0… 3.0 MiB"
    );
}

#[test]
fn unit_banner_follows_offer_download_and_install() {
    let mut state = UpdateState::new(AutomaticChecks::Never);
    assert!(!state.banner_visible());
    state.status = Some(UpdateStatus::UpToDate);
    assert!(!state.banner_visible());
    state.downloading = Some(Downloading {
        version: Version::new(0, 3, 0),
        page: String::new(),
        read: 0,
        total: None,
    });
    assert!(state.banner_visible());
    state.downloading = None;
    state.installed = Some((Version::new(0, 3, 0), PathBuf::from("orin")));
    state.dismissed = true;
    assert!(state.banner_visible(), "an installed update stays visible");
}

#[test]
fn unit_the_event_flag_reads_as_the_kind_of_check() {
    assert_eq!(CheckKind::from(true), CheckKind::Manual);
    assert_eq!(CheckKind::from(false), CheckKind::Automatic);
}

#[test]
fn unit_automatic_checks_follow_the_setting_unless_turned_off() {
    assert_eq!(
        UpdateState::default().automatic_checks,
        AutomaticChecks::AsSet
    );
    assert_eq!(
        UpdateState::new(AutomaticChecks::Never).automatic_checks,
        AutomaticChecks::Never
    );
}

/// The banner's words when installing 0.4.0 fails with `error`.
fn failure(error: UpdateError) -> String {
    messages::install_failure(
        &error,
        &Downloading {
            version: Version::new(0, 4, 0),
            page: "https://example.test/release".into(),
            read: 0,
            total: None,
        },
    )
}

#[test]
fn unit_each_way_an_install_fails_says_what_to_do() {
    assert_eq!(
        failure(UpdateError::Signature),
        "The download of Orin 0.4.0 isn't signed with Orin's release key, so it wasn't installed."
    );
    assert_eq!(
        failure(UpdateError::Network("the request timed out".into())),
        "Orin 0.4.0 couldn't be downloaded: the request timed out. Try again, or download it from \
         https://example.test/release"
    );
    assert_eq!(
        failure(UpdateError::Replace {
            path: "C:\\Orin\\orin.exe".into(),
            reason: "access is denied".into(),
        }),
        "Orin couldn't replace itself at C:\\Orin\\orin.exe: access is denied. Download it from \
         the release page instead: https://example.test/release"
    );
    assert_eq!(
        failure(UpdateError::ReplacedMeanwhile),
        "This copy of Orin was already updated or moved since it started. Close it and start Orin \
         again."
    );
}
