/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 04:17:06.800171
+ Revised: 	2026/12/27 04:17:06.800171
*/

//! The note in the tree where an open folder's entries would be.

use crate::texts::files as texts;

/// Why an open folder shows no entries.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Absent {
    Loading,
    /// Its read couldn't start (which the error banner says).
    NotRead,
    NoEntries,
}

impl Absent {
    pub(super) fn text(self) -> &'static str {
        match self {
            Self::Loading => texts::loading(),
            Self::NotRead => texts::not_read(),
            Self::NoEntries => texts::empty_folder(),
        }
    }
}
