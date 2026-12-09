/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 08:14:18.197864
+ Revised: 	2026/12/02 16:35:24.232396
*/

//! How full the session's context is and what it has cost, as ACP's `usage_update` reports them.

use serde::{Deserialize, Serialize};

/// The context the session has used, as ACP's `usage_update` reports it, in tokens.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContextUsage {
    pub used: u64,
    /// Never 0, and never under `used`: a report saying otherwise is skipped.
    pub size: u64,
    pub cost: Option<Cost>,
}

impl ContextUsage {
    /// The share of the context used, in whole per cent, rounded down so 79.9% reads 79.
    pub fn percent(&self) -> u64 {
        self.used.saturating_mul(100) / self.size.max(1)
    }
}

/// What the session has cost so far. The amount is the agent's number written out as text,
/// because the snapshot compares exactly (`Eq`) and a float can't; it is parsed only to show it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Cost {
    pub amount: String,
    pub currency: String,
}
