// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 12:25:48.191778
//+ Revised: 	2026/11/16 12:25:48.191778
// -----------------------------------------------------------------------------

//! What the update check remembers between runs.

use serde::{Deserialize, Serialize};

/// Longest version text accepted from the settings file.
pub(super) const MAX_VERSION_TEXT: usize = 64;

/// The update check's choices and memory (Settings › Updates).
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(default)]
pub struct Updates {
    /// Check once a day without being asked; on by default.
    pub check_automatically: bool,
    /// When the last check succeeded, in seconds since the Unix epoch.
    pub last_check: Option<u64>,
    /// A release the user chose to skip; newer ones are offered again.
    pub skipped_version: Option<String>,
}

impl Default for Updates {
    fn default() -> Self {
        Self {
            check_automatically: true,
            last_check: None,
            skipped_version: None,
        }
    }
}

impl Updates {
    /// The skipped version, if it is one.
    pub fn skipped(&self) -> Option<semver::Version> {
        semver::Version::parse(self.skipped_version.as_deref()?).ok()
    }
}
