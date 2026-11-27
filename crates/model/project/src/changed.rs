// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 17:55:47.255974
//+ Revised: 	2026/11/26 06:49:01.216772
// -----------------------------------------------------------------------------

//! A file an agent reported changing, as the review lists it.

use crate::LineChange;
use std::path::PathBuf;

/// One file the agent changed: as it reported it, as a path in the project, and how it changed;
/// `change` is `None` once the file matches the last commit again (or outside Git); `gone` when it
/// is no longer on disk, which outside Git nothing else says.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChangedFile {
    pub reported: PathBuf,
    pub path: PathBuf,
    pub change: Option<LineChange>,
    pub gone: bool,
}
