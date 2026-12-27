/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 03:49:33.124236
+ Revised: 	2026/12/27 03:49:33.124236
*/

//! Why an update step failed. Each error's `Display` is English, for the log and the release tools;
//! `sentence` says the same on screen, in the language in use. What the system answered is passed on
//! as it worded it.

mod network;
mod replacing;
#[cfg(test)]
mod tests;

pub use network::NetworkFault;
pub use replacing::ReplaceFault;

use crate::texts::failure as texts;
use std::io::ErrorKind;

/// Why an update step failed, in words the status line and the error banner can show.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum UpdateError {
    #[error("{0}")]
    Network(NetworkFault),
    #[error("the server answered {0}")]
    Status(u16),
    /// The part is named in English; [`UpdateError::sentence`] finds its other names by it.
    #[error("the answer was missing {0}")]
    Parse(&'static str),
    #[error("{0:?} is not a version number")]
    Version(String),
    #[error("the download didn't match its checksum")]
    Checksum,
    #[error("the download isn't signed with Orin's release key")]
    Signature,
    #[error("the download is larger than {0} MiB")]
    TooLarge(u64),
    #[error("the download was cancelled")]
    Cancelled,
    /// The running executable couldn't be replaced; the previous version is still in place.
    #[error("Orin couldn't replace itself at {path}: {reason}")]
    Replace { path: String, reason: ReplaceFault },
    /// The file this process runs from was replaced or moved since it started.
    #[error("this copy of Orin was already updated or moved since it started")]
    ReplacedMeanwhile,
    #[error("the download couldn't be saved ({0})")]
    NotSaved(ErrorKind),
    #[error("Orin couldn't find its own file ({0})")]
    OwnFileNotFound(ErrorKind),
    #[error("the download couldn't be made startable ({0})")]
    NotStartable(ErrorKind),
    /// Anything else, in the words of whoever saw it fail.
    #[error("{0}")]
    Io(String),
}

/// A part's name in [`UpdateError::Parse`], and what says it in the language in use.
type Part = (&'static str, fn() -> &'static str);

/// What an answer can miss.
const PARTS: [Part; 7] = [
    ("JSON", texts::part_json),
    ("the release page", texts::part_release_page),
    ("the checksum", texts::part_checksum),
    ("the signature", texts::part_signature),
    ("the release key", texts::part_release_key),
    ("the trusted comment", texts::part_trusted_comment),
    ("the secret key", texts::part_secret_key),
];

fn part_text(name: &'static str) -> &'static str {
    let known = PARTS.iter().find(|(part, _)| *part == name);
    known.map_or(name, |(_, text)| text())
}

impl UpdateError {
    /// The reason in the language in use, to put in a longer sentence; the log takes its `Display`.
    pub fn sentence(&self) -> String {
        match self {
            Self::Network(fault) => fault.sentence(),
            Self::Status(status) => texts::status(status),
            Self::Parse(part) => texts::missing(part_text(part)),
            Self::Version(version) => texts::not_a_version(format!("{version:?}")),
            Self::Checksum => texts::checksum().into(),
            Self::Signature => texts::signature().into(),
            Self::TooLarge(limit) => texts::too_large(limit),
            Self::Cancelled => texts::cancelled().into(),
            Self::Replace { path, reason } => texts::not_replaced(path, reason.sentence()),
            Self::ReplacedMeanwhile => texts::replaced_meanwhile().into(),
            Self::NotSaved(kind) => texts::not_saved(kind),
            Self::OwnFileNotFound(kind) => texts::own_file_not_found(kind),
            Self::NotStartable(kind) => texts::not_startable(kind),
            Self::Io(words) => words.clone(),
        }
    }
}
