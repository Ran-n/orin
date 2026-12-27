/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 08:24:31.719825
+ Revised: 	2026/12/27 04:03:55.237112
*/

//! What the context meter's tooltip says: the tokens used of the context, the cost so far, and
//! the agent's `/compact` when it offers one.

use crate::{formats::grouped, texts::message_box as texts};
use orin_agents::{AvailableCommand, ContextUsage};

/// The agent command that frees context, named in the tooltip when the agent offers it.
const COMPACT: &str = "compact";

/// "53,000 of 200,000 tokens of context used (26%)", then the cost and `/compact` when known.
pub fn tooltip(usage: &ContextUsage, commands: &[AvailableCommand]) -> String {
    let (used, size) = (grouped(usage.used), grouped(usage.size));
    let percent = usage.percent();
    let text = match &usage.cost {
        Some(cost) => {
            let cost = money(&cost.amount, &cost.currency);
            texts::context_used_costing(used, size, percent, cost)
        }
        None => texts::context_used(used, size, percent),
    };
    if commands.iter().any(|command| command.name == COMPACT) {
        texts::context_to_free(text)
    } else {
        text
    }
}

/// "$0.05" in US dollars, "0.05 EUR" in anything else; an amount that isn't a number is shown
/// as the agent wrote it.
pub(super) fn money(amount: &str, currency: &str) -> String {
    let amount = amount
        .parse::<f64>()
        .map(|amount| format!("{amount:.2}"))
        .unwrap_or_else(|_| amount.to_owned());
    if currency.eq_ignore_ascii_case("USD") {
        format!("${amount}")
    } else {
        format!("{amount} {currency}")
    }
}
