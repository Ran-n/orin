/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/10 00:24:23.209057
+ Revised: 	2026/12/10 00:24:48.173314
*/

//! The Settings line for each answer a check can end with, and a source that panics.

use super::{releases::release, sources, v};
use crate::{
    check::{UpdateStatus, check},
    release::{Release, UpdateError},
    source::ReleaseSource,
};

#[test]
fn unit_a_release_without_this_systems_build_says_so() {
    let (sources, _) = sources(vec![Ok(release("0.3.0", &["macos-aarch64"]))]);
    let status = check(&sources, &v("0.2.0"), Some("linux-x86_64"), None);
    assert_eq!(status, UpdateStatus::NoBuild(v("0.3.0")));
    assert_eq!(
        status.message("14:02"),
        "Orin 0.3.0 is out, but has no build for this system yet."
    );
}

#[test]
fn unit_a_skipped_release_says_it_was_skipped_and_when_it_was_checked() {
    let (sources, _) = sources(vec![Ok(release("0.3.0", &["linux-x86_64"]))]);
    let status = check(
        &sources,
        &v("0.2.0"),
        Some("linux-x86_64"),
        Some(&v("0.3.0")),
    );
    assert_eq!(status, UpdateStatus::Skipped(v("0.3.0")));
    assert_eq!(
        status.message("09:15"),
        "Orin 0.3.0 is available; you chose to skip it (checked 09:15)."
    );
}

/// A source whose answer panics, as a bug in a forge's reader would.
struct Panicking;

impl ReleaseSource for Panicking {
    fn name(&self) -> &'static str {
        "GitHub"
    }

    fn latest(&self) -> Result<Release, UpdateError> {
        panic!("a reader bug")
    }
}

#[test]
fn regression_a_source_that_panics_fails_the_check_with_a_reason_instead_of_crashing() {
    let sources: Vec<Box<dyn ReleaseSource + Send + Sync>> = vec![Box::new(Panicking)];
    let status = check(&sources, &v("0.2.0"), Some("linux-x86_64"), None);
    let UpdateStatus::Failed(reasons) = &status else {
        panic!("{status:?}")
    };
    assert_eq!(
        reasons,
        &[("GitHub", "the check stopped unexpectedly".to_owned())]
    );
    assert_eq!(
        status.message("14:02"),
        "Couldn't check for updates: GitHub: the check stopped unexpectedly."
    );
}
