/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 03:49:33.235569
+ Revised: 	2026/12/27 03:49:33.235569
*/

//! Each error says on screen, in English, what it says in the log, and has its Galician.

use super::{NetworkFault, PARTS, ReplaceFault, UpdateError};
use orin_i18n::{Language, within};
use std::io::{self, ErrorKind};

fn replace(reason: ReplaceFault) -> UpdateError {
    UpdateError::Replace {
        path: "/opt/orin".into(),
        reason,
    }
}

fn network() -> [UpdateError; 11] {
    [
        NetworkFault::TimedOut,
        NetworkFault::HostNotFound,
        NetworkFault::NotConnected,
        NetworkFault::AnswerTooLarge,
        NetworkFault::NotHttps,
        NetworkFault::NotSecure,
        NetworkFault::ConnectionBroke(ErrorKind::ConnectionReset),
        NetworkFault::DownloadBroke(ErrorKind::UnexpectedEof),
        NetworkFault::Failed,
        NetworkFault::TookTooLong(30),
        NetworkFault::Stopped,
    ]
    .map(UpdateError::Network)
}

fn steps() -> [UpdateError; 13] {
    [
        UpdateError::Status(503),
        UpdateError::Version("latest".into()),
        UpdateError::Checksum,
        UpdateError::Signature,
        UpdateError::TooLarge(512),
        UpdateError::Cancelled,
        UpdateError::ReplacedMeanwhile,
        UpdateError::NotSaved(ErrorKind::StorageFull),
        UpdateError::OwnFileNotFound(ErrorKind::NotFound),
        UpdateError::NotStartable(ErrorKind::PermissionDenied),
        replace(ReplaceFault::NoFolder),
        replace(ReplaceFault::NewVersionGone),
        replace(ReplaceFault::CopyKept {
            reason: Box::new("access is denied".into()),
            copy: "/opt/orin.old".into(),
        }),
    ]
}

#[test]
fn unit_the_screen_says_in_english_what_the_log_does() {
    let parts = PARTS.map(|(part, _)| UpdateError::Parse(part));
    for error in network().into_iter().chain(steps()).chain(parts) {
        assert_eq!(error.sentence(), error.to_string());
        let galician = within(Language::Galician, || error.sentence());
        assert_ne!(galician, error.to_string());
    }
}

#[test]
fn unit_a_missing_part_is_named_in_galician() {
    within(Language::Galician, || {
        let missing = UpdateError::Parse(crate::signature::SECRET_KEY);
        assert_eq!(missing.sentence(), "á resposta fáltalle a clave secreta");
    });
}

#[test]
fn unit_a_reason_of_orins_own_is_found_in_the_systems_error() {
    let own = io::Error::other(ReplaceFault::NewVersionGone);
    assert_eq!(ReplaceFault::from(&own), ReplaceFault::NewVersionGone);
    let system = io::Error::other("the disk is full");
    assert_eq!(ReplaceFault::from(&system), "the disk is full".into());
}
