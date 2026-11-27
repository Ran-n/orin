// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 12:25:48.714067
//+ Revised: 	2026/11/24 07:48:15.243085
// -----------------------------------------------------------------------------

//! Tests of what a check decides from the sources' answers, with fakes standing in for the forges.

use super::*;
use proptest::prelude::*;
use releases::{bridge_signed_release, release, release_without_checksums, unsigned_release};
use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};

mod releases;

struct Fake {
    name: &'static str,
    answer: Result<Release, UpdateError>,
    calls: Arc<AtomicUsize>,
}

impl ReleaseSource for Fake {
    fn name(&self) -> &'static str {
        self.name
    }

    fn latest(&self) -> Result<Release, UpdateError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        self.answer.clone()
    }
}

fn sources(
    answers: Vec<Result<Release, UpdateError>>,
) -> (
    Vec<Box<dyn ReleaseSource + Send + Sync>>,
    Vec<Arc<AtomicUsize>>,
) {
    let names = ["GitHub", "GitLab"];
    let mut counters = Vec::new();
    let sources = answers
        .into_iter()
        .zip(names)
        .map(|(answer, name)| {
            let calls = Arc::new(AtomicUsize::new(0));
            counters.push(calls.clone());
            Box::new(Fake {
                name,
                answer,
                calls,
            }) as Box<dyn ReleaseSource + Send + Sync>
        })
        .collect();
    (sources, counters)
}

const TARGET: &str = "linux-x86_64";

fn v(text: &str) -> Version {
    Version::parse(text).unwrap()
}

#[test]
fn unit_newer_release_is_available() {
    let (sources, _) = sources(vec![Ok(release("0.3.0", &crate::target::TARGETS))]);
    let status = check(&sources, &v("0.2.0"), Some(TARGET), None);
    let UpdateStatus::Available {
        asset,
        checksum,
        signature,
        ..
    } = &status
    else {
        panic!("{status:?}")
    };
    assert_eq!(asset.name, "orin-0.3.0-linux-x86_64-portable");
    assert_eq!(checksum.name, "orin-0.3.0-linux-x86_64-portable.b3");
    assert_eq!(signature.name, "orin-0.3.0-linux-x86_64-portable.minisig");
    assert_eq!(
        status.message("14:02"),
        "Orin 0.3.0 is available (checked 14:02)."
    );
    assert_eq!(status.offered(), Some(&v("0.3.0")));
}

#[test]
fn unit_same_or_older_is_up_to_date() {
    for latest in ["0.2.0", "0.1.9"] {
        let (sources, _) = sources(vec![Ok(release(latest, &[TARGET]))]);
        let status = check(&sources, &v("0.2.0"), Some(TARGET), None);
        assert_eq!(status, UpdateStatus::UpToDate, "{latest}");
        assert_eq!(
            status.message("09:15"),
            "Orin is up to date (checked 09:15)."
        );
    }
}

#[test]
fn unit_missing_asset_or_checksum_is_no_build() {
    for answer in [
        release("0.3.0", &["windows-x86_64"]),
        release_without_checksums("0.3.0", &[TARGET]),
        // A release nobody signed is never offered, however complete it looks.
        unsigned_release("0.3.0", &[TARGET]),
        // Orin 0.3.0's `.sig` alone doesn't count: this version reads `.minisig`.
        bridge_signed_release("0.3.0", TARGET),
    ] {
        let (sources, _) = sources(vec![Ok(answer)]);
        let status = check(&sources, &v("0.2.0"), Some(TARGET), None);
        assert_eq!(status, UpdateStatus::NoBuild(v("0.3.0")));
        assert_eq!(
            status.message("x"),
            "Orin 0.3.0 is out, but has no build for this system yet."
        );
    }
}

#[test]
fn unit_skipped_version_stays_quiet_until_a_newer_one() {
    let (quiet, _) = sources(vec![Ok(release("0.3.0", &[TARGET]))]);
    assert_eq!(
        check(&quiet, &v("0.2.0"), Some(TARGET), Some(&v("0.3.0"))),
        UpdateStatus::Skipped(v("0.3.0"))
    );
    let (newer, _) = sources(vec![Ok(release("0.3.1", &[TARGET]))]);
    let status = check(&newer, &v("0.2.0"), Some(TARGET), Some(&v("0.3.0")));
    assert_eq!(status.offered(), Some(&v("0.3.1")));
}

#[test]
fn unit_prerelease_only_offered_to_prerelease() {
    let (sources_a, _) = sources(vec![Ok(release("0.3.0-rc.1", &[TARGET]))]);
    assert_eq!(
        check(&sources_a, &v("0.2.0"), Some(TARGET), None),
        UpdateStatus::UpToDate
    );
    let (sources_b, _) = sources(vec![Ok(release("0.3.0-rc.2", &[TARGET]))]);
    assert!(
        check(&sources_b, &v("0.3.0-rc.1"), Some(TARGET), None)
            .offered()
            .is_some()
    );
}

#[test]
fn unit_one_failing_source_leaves_the_other_ones_answer() {
    for answers in [
        vec![
            Err(UpdateError::Status(403)),
            Ok(release("0.3.0", &[TARGET])),
        ],
        vec![
            Ok(release("0.3.0", &[TARGET])),
            Err(UpdateError::Status(503)),
        ],
    ] {
        let (one_down, calls) = sources(answers);
        assert_eq!(
            check(&one_down, &v("0.2.0"), Some(TARGET), None).offered(),
            Some(&v("0.3.0"))
        );
        assert_eq!(calls[0].load(Ordering::SeqCst), 1);
        assert_eq!(calls[1].load(Ordering::SeqCst), 1);
    }
}

#[test]
fn unit_every_source_is_asked_and_the_newest_release_wins() {
    // A forge that hides the newest release (GitHub here, then GitLab) no longer hides it.
    for (github, gitlab) in [("0.3.0", "0.4.0"), ("0.4.0", "0.3.0")] {
        let (working, calls) = sources(vec![
            Ok(release(github, &[TARGET])),
            Ok(release(gitlab, &[TARGET])),
        ]);
        assert_eq!(
            check(&working, &v("0.2.0"), Some(TARGET), None).offered(),
            Some(&v("0.4.0")),
            "GitHub {github}, GitLab {gitlab}"
        );
        assert_eq!(calls[0].load(Ordering::SeqCst), 1);
        assert_eq!(calls[1].load(Ordering::SeqCst), 1, "GitLab is always asked");
    }
    // The same version from both: the first source's files are the ones offered.
    let mut second = release("0.3.0", &[TARGET]);
    for asset in &mut second.assets {
        asset.url = asset.url.replace("example.invalid", "second.invalid");
    }
    let (tied, _) = sources(vec![Ok(release("0.3.0", &[TARGET])), Ok(second)]);
    let UpdateStatus::Available { asset, .. } = check(&tied, &v("0.2.0"), Some(TARGET), None)
    else {
        panic!("0.3.0 is offered")
    };
    assert!(asset.url.contains("example.invalid"), "{}", asset.url);
    // One forge still on an old release doesn't make a current copy look outdated or newer.
    let (stale, _) = sources(vec![
        Ok(release("0.2.0", &[TARGET])),
        Ok(release("0.1.0", &[TARGET])),
    ]);
    assert_eq!(
        check(&stale, &v("0.2.0"), Some(TARGET), None),
        UpdateStatus::UpToDate
    );
}

#[test]
fn unit_both_failures_are_reported() {
    let (sources, _) = sources(vec![
        Err(UpdateError::Status(429)),
        Err(UpdateError::Network("the request timed out".into())),
    ]);
    let status = check(&sources, &v("0.2.0"), Some(TARGET), None);
    assert_eq!(
        status.message("x"),
        "Couldn't check for updates: GitHub: the server answered 429; GitLab: the request timed out."
    );
}

#[test]
fn unit_source_build_never_asks() {
    let (sources, calls) = sources(vec![Ok(release("9.0.0", &[TARGET]))]);
    let status = check(&sources, &v("0.2.0"), None, None);
    assert_eq!(status, UpdateStatus::SourceBuild);
    assert_eq!(calls[0].load(Ordering::SeqCst), 0);
    assert!(status.message("x").contains("built from source"));
}

fn version() -> impl Strategy<Value = Version> {
    (0u64..4, 0u64..4, 0u64..4, prop::option::of(1u64..3)).prop_map(|(major, minor, patch, rc)| {
        let mut version = Version::new(major, minor, patch);
        if let Some(rc) = rc {
            version.pre = semver::Prerelease::new(&format!("rc.{rc}")).unwrap();
        }
        version
    })
}

proptest! {
    #[test]
    fn property_offered_exactly_when_newer_and_prerelease_rule_holds(a in version(), b in version()) {
        let (sources, _) = sources(vec![Ok(release(&b.to_string(), &[TARGET]))]);
        let offered = check(&sources, &a, Some(TARGET), None).offered().is_some();
        prop_assert_eq!(offered, b > a && (b.pre.is_empty() || !a.pre.is_empty()));
    }
}

#[test]
fn unit_a_release_with_only_the_older_names_offers_nothing() {
    let version = v("0.3.0");
    let legacy = crate::target::legacy_asset_name(&version, TARGET);
    let assets = [
        legacy.clone(),
        checksum_name(&legacy),
        signature_name(&legacy),
    ]
    .into_iter()
    .map(|name| Asset {
        url: format!("https://example.invalid/{name}"),
        name,
    })
    .collect();
    let mut only_legacy = release("0.3.0", &[]);
    only_legacy.assets = assets;
    let (sources, _) = sources(vec![Ok(only_legacy)]);
    let status = check(&sources, &v("0.2.0"), Some(TARGET), None);
    assert!(matches!(status, UpdateStatus::NoBuild(_)), "{status:?}");
}

#[test]
fn regression_a_prerelease_on_one_forge_does_not_hide_a_stable_release_on_the_other() {
    for (github, gitlab) in [("0.4.1", "0.5.0-rc.1"), ("0.5.0-rc.1", "0.4.1")] {
        let (mixed, _) = sources(vec![
            Ok(release(github, &[TARGET])),
            Ok(release(gitlab, &[TARGET])),
        ]);
        assert_eq!(
            check(&mixed, &v("0.4.0"), Some(TARGET), None).offered(),
            Some(&v("0.4.1")),
            "GitHub {github}, GitLab {gitlab}"
        );
        // Someone on a pre-release is still offered the newest of all.
        assert_eq!(
            check(&mixed, &v("0.5.0-beta.1"), Some(TARGET), None).offered(),
            Some(&v("0.5.0-rc.1"))
        );
    }
}

#[test]
fn unit_only_prereleases_and_a_failure_is_up_to_date_not_a_failure() {
    let (sources, _) = sources(vec![
        Err(UpdateError::Status(503)),
        Ok(release("0.5.0-rc.1", &[TARGET])),
    ]);
    assert_eq!(
        check(&sources, &v("0.4.0"), Some(TARGET), None),
        UpdateStatus::UpToDate
    );
}

#[test]
fn unit_an_offer_respects_a_skip_chosen_while_the_check_ran() {
    let (sources, _) = sources(vec![Ok(release("0.3.0", &[TARGET]))]);
    let offer = check(&sources, &v("0.2.0"), Some(TARGET), None);
    for skipped in ["0.3.0", "0.4.0"] {
        assert_eq!(
            offer.clone().respecting(Some(&v(skipped))),
            UpdateStatus::Skipped(v("0.3.0"))
        );
    }
    assert_eq!(offer.clone().respecting(Some(&v("0.2.9"))), offer);
    assert_eq!(offer.clone().respecting(None), offer);
    let up_to_date = UpdateStatus::UpToDate;
    assert_eq!(up_to_date.clone().respecting(Some(&v("9.0.0"))), up_to_date);
}
