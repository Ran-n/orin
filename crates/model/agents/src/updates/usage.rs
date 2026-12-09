/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 08:14:36.424025
+ Revised: 	2026/12/02 16:35:25.298181
*/

//! The agent's usage reports (`usage_update`): how much of the context is used, its size, and
//! what the session has cost. Each well-formed report replaces the last; a malformed one is
//! skipped, keeping the last good reading.

use super::Malformed;
use crate::{AgentSnapshot, ContextUsage, Cost, limits::label};
use anyhow::Result;
use serde_json::Value;

pub(in crate::updates) fn usage(state: &mut AgentSnapshot, update: &Value) -> Result<()> {
    // The window alone still feeds a handoff's budget, even from a report too short to show.
    let size = update["size"].as_u64().filter(|size| *size > 0);
    if let Some(size) = size {
        state.context_window = Some(size);
    }
    let size = size.ok_or(Malformed("Agent usage update has no context size."))?;
    let used = update["used"]
        .as_u64()
        .ok_or(Malformed("Agent usage update has no tokens used."))?;
    if used > size {
        return Err(Malformed("Agent usage update uses more than its context.").into());
    }
    state.usage = Some(ContextUsage {
        used,
        size,
        cost: cost(&update["cost"])?,
    });
    Ok(())
}

/// The cost, when the report carries one; one without a finite amount or a currency is malformed.
fn cost(cost: &Value) -> Result<Option<Cost>> {
    if cost.is_null() {
        return Ok(None);
    }
    let amount = cost["amount"]
        .as_f64()
        .filter(|amount| amount.is_finite())
        .ok_or(Malformed("Agent usage cost has no amount."))?;
    let currency = cost["currency"]
        .as_str()
        .filter(|currency| !currency.trim().is_empty())
        .ok_or(Malformed("Agent usage cost has no currency."))?;
    Ok(Some(Cost {
        amount: amount.to_string(),
        currency: label(currency.trim()),
    }))
}
