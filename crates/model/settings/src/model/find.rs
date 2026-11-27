// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 22:27:51.731372
//+ Revised: 	2026/11/24 07:47:56.117379
// -----------------------------------------------------------------------------

//! The editor's find bar, remembered between runs: the last query and the case toggle.

use serde::{Deserialize, Serialize};

/// The longest query kept, in characters; a longer one is saved up to here.
pub const MAX_FIND_QUERY: usize = 1_000;

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(default)]
pub struct FindSettings {
    /// What was last searched for.
    pub query: String,
    /// Match case (the find bar's Aa); off by default.
    pub case: bool,
}
