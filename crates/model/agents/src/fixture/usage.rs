/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 08:16:16.952737
+ Revised: 	2026/12/02 16:35:23.968802
*/

//! The fixture's usage reports: each answered turn uses `PER_TURN` more of a `CONTEXT_SIZE`
//! context, with a cost of 5 cents per turn's worth; mode `no-usage` reports none, as agents that
//! never send `usage_update` don't. "Use 62% of the context" sets the reading at once, so the
//! rendered tests can show the meter at any fill without many turns.

use super::{Fixture, update};
use serde_json::{Value, json};

/// The context window the fixture reports, in tokens.
pub const CONTEXT_SIZE: u64 = 200_000;
/// What each answered turn adds to the context used, in tokens.
pub const PER_TURN: u64 = 30_000;
/// Tokens per cent of cost: a turn's worth costs 5 cents.
const TOKENS_PER_CENT: u64 = PER_TURN / 5;

/// The percentage a "Use <n>% of the context" message asks for, from 0 to 100.
pub(super) fn filled_to(text: &str) -> Option<u64> {
    let percent = text
        .strip_prefix("Use ")?
        .strip_suffix("% of the context")?;
    percent.parse().ok().filter(|percent| *percent <= 100)
}

impl Fixture {
    /// After an answered turn: the context grows by a turn's worth, up to its size.
    pub(super) fn grow_context(&mut self) -> anyhow::Result<()> {
        self.context_used = (self.context_used + PER_TURN).min(CONTEXT_SIZE);
        self.report_usage()
    }

    /// Set the context to `percent` of its size, report it and end the turn.
    pub(super) fn fill_context(&mut self, percent: u64) -> anyhow::Result<()> {
        self.context_used = CONTEXT_SIZE * percent / 100;
        self.report_usage()?;
        self.finish("end_turn")
    }

    fn report_usage(&self) -> anyhow::Result<()> {
        if self.mode == "no-usage" {
            return Ok(());
        }
        update(usage_update(self.context_used))
    }
}

/// The `usage_update` for `used` tokens, with its cost in US dollars.
fn usage_update(used: u64) -> Value {
    let dollars = (used / TOKENS_PER_CENT) as f64 / 100.0;
    json!({"sessionUpdate":"usage_update","used":used,"size":CONTEXT_SIZE,
        "cost":{"amount":dollars,"currency":"USD"}})
}
