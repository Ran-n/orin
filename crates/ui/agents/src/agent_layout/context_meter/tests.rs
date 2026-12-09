/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 08:24:31.743344
+ Revised: 	2026/12/02 16:35:26.961600
*/

//! The meter's colour, its tooltip's words, and the thresholds that show it.

use super::{
    words::{grouped, money},
    *,
};
use orin_agents::AvailableCommand;
use orin_agents::Cost;

fn usage(used: u64, cost: Option<(&str, &str)>) -> ContextUsage {
    ContextUsage {
        used,
        size: 200_000,
        cost: cost.map(|(amount, currency)| Cost {
            amount: amount.into(),
            currency: currency.into(),
        }),
    }
}

fn command(name: &str) -> AvailableCommand {
    AvailableCommand {
        name: name.into(),
        description: String::new(),
        hint: None,
    }
}

#[test]
fn unit_the_colour_warns_from_80_and_alarms_from_95() {
    assert_eq!(tone(0), Tone::Muted);
    assert_eq!(tone(79), Tone::Muted);
    assert_eq!(tone(80), Tone::Warning);
    assert_eq!(tone(94), Tone::Warning);
    assert_eq!(tone(95), Tone::Error);
    assert_eq!(tone(100), Tone::Error);
}

#[test]
fn unit_the_tooltip_gives_tokens_and_rounds_the_share_down() {
    assert_eq!(
        tooltip(&usage(53_000, None), &[]),
        "53,000 of 200,000 tokens of context used (26%)"
    );
    assert_eq!(grouped(0), "0");
    assert_eq!(grouped(999), "999");
    assert_eq!(grouped(1_000), "1,000");
    assert_eq!(grouped(1_234_567), "1,234,567");
}

#[test]
fn unit_the_tooltip_adds_the_cost_in_dollars_or_with_its_code() {
    assert_eq!(
        tooltip(&usage(53_000, Some(("0.05", "USD"))), &[]),
        "53,000 of 200,000 tokens of context used (26%) · $0.05 so far"
    );
    assert_eq!(
        tooltip(&usage(53_000, Some(("0.05", "EUR"))), &[]),
        "53,000 of 200,000 tokens of context used (26%) · 0.05 EUR so far"
    );
    assert_eq!(money("1.5", "usd"), "$1.50");
    assert_eq!(money("lots", "EUR"), "lots EUR");
}

#[test]
fn unit_the_tooltip_names_compact_only_when_the_agent_offers_it() {
    let reading = usage(53_000, Some(("0.05", "USD")));
    assert_eq!(
        tooltip(&reading, &[command("review"), command("compact")]),
        "53,000 of 200,000 tokens of context used (26%) · $0.05 so far. Run /compact to free some"
    );
    assert!(!tooltip(&reading, &[command("review")]).contains("compact"));
}

#[test]
fn unit_the_meter_shows_past_each_threshold_and_never_without_a_report() {
    let at = |percent: u64| usage(percent * 2_000, None);
    for (from, hidden, seen) in [
        (ContextFrom::Zero, None, 0),
        (ContextFrom::Quarter, Some(25), 26),
        (ContextFrom::Half, Some(50), 51),
        (ContextFrom::ThreeQuarters, Some(75), 76),
    ] {
        if let Some(hidden) = hidden {
            assert!(
                shown(Some(&at(hidden)), from).is_none(),
                "{from:?} at {hidden}"
            );
        }
        assert!(shown(Some(&at(seen)), from).is_some(), "{from:?} at {seen}");
        assert!(shown(None, from).is_none());
    }
}
