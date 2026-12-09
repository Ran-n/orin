/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 08:24:31.719825
+ Revised: 	2026/12/02 16:35:26.986682
*/

//! What the context meter's tooltip says: the tokens used of the context, the cost so far, and
//! the agent's `/compact` when it offers one.

use orin_agents::{AvailableCommand, ContextUsage};

/// The agent command that frees context, named in the tooltip when the agent offers it.
const COMPACT: &str = "compact";

/// "53,000 of 200,000 tokens of context used (26%)", then the cost and `/compact` when known.
pub fn tooltip(usage: &ContextUsage, commands: &[AvailableCommand]) -> String {
    let mut text = format!(
        "{} of {} tokens of context used ({}%)",
        grouped(usage.used),
        grouped(usage.size),
        usage.percent()
    );
    if let Some(cost) = &usage.cost {
        text.push_str(&format!(
            " · {} so far",
            money(&cost.amount, &cost.currency)
        ));
    }
    if commands.iter().any(|command| command.name == COMPACT) {
        text.push_str(". Run /compact to free some");
    }
    text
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

/// `n` with a comma between each group of three digits.
pub(super) fn grouped(n: u64) -> String {
    let digits = n.to_string();
    let mut text = String::with_capacity(digits.len() + digits.len() / 3);
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            text.push(',');
        }
        text.push(digit);
    }
    text
}
