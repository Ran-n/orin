/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 08:15:04.096287
+ Revised: 	2026/12/02 16:35:25.146498
*/

//! Usage reports: the context window a handoff budgets with, and the meter's reading, which a
//! malformed report never replaces.

use super::*;
use crate::{ContextUsage, Cost};

fn report(update: serde_json::Value) -> serde_json::Value {
    json!({"sessionId":"session","update":update})
}

fn usage(fields: serde_json::Value) -> serde_json::Value {
    let mut update = fields;
    update["sessionUpdate"] = json!("usage_update");
    report(update)
}

#[test]
fn unit_a_usage_report_gives_the_context_window_and_a_handoffs_filter_skips_it() {
    let mut state = working();
    updates::apply(
        &mut state,
        &report(json!({"sessionUpdate":"usage_update","used":10,"size":200_000})),
    )
    .unwrap();
    assert_eq!(state.context_window, Some(200_000));
    updates::apply_or_skip(
        &mut state,
        &report(json!({"sessionUpdate":"usage_update","used":12})),
    )
    .unwrap();
    assert_eq!(
        state.context_window,
        Some(200_000),
        "a report without a size changes nothing"
    );
    let usage = report(json!({"sessionUpdate":"usage_update","size":1}));
    assert!(
        !updates::is_conversation(&usage),
        "a handoff still reads usage"
    );
    for kind in [
        "agent_message_chunk",
        "agent_thought_chunk",
        "tool_call",
        "tool_call_update",
        "plan",
    ] {
        let update = report(json!({"sessionUpdate":kind}));
        assert!(
            updates::is_conversation(&update),
            "{kind} stays out of a handoff"
        );
    }
}

#[test]
fn unit_a_usage_report_is_kept_and_the_next_replaces_it() {
    let mut state = working();
    updates::apply(&mut state, &usage(json!({"used":53_000,"size":200_000}))).unwrap();
    let first = ContextUsage {
        used: 53_000,
        size: 200_000,
        cost: None,
    };
    assert_eq!(state.usage, Some(first));
    updates::apply(&mut state, &usage(json!({"used":90_000,"size":200_000}))).unwrap();
    assert_eq!(state.usage.as_ref().map(|usage| usage.used), Some(90_000));
    assert_eq!(
        AgentSnapshot::new(state.provider).usage,
        None,
        "a new session has none"
    );
}

#[test]
fn unit_malformed_usage_is_skipped_and_the_last_good_reading_stays() {
    let mut state = working();
    updates::apply(&mut state, &usage(json!({"used":10,"size":100}))).unwrap();
    for bad in [
        json!({"used":10,"size":0}),
        json!({"used":101,"size":100}),
        json!({"size":100}),
        json!({"used":"ten","size":100}),
        json!({"used":10,"size":100,"cost":{"amount":"lots","currency":"USD"}}),
        json!({"used":10,"size":100,"cost":{"amount":1.0,"currency":" "}}),
    ] {
        assert!(
            updates::apply(&mut state, &usage(bad.clone())).is_err(),
            "{bad}"
        );
        updates::apply_or_skip(&mut state, &usage(bad)).unwrap();
        assert_eq!(
            state.usage.as_ref().map(|usage| (usage.used, usage.size)),
            Some((10, 100))
        );
    }
}

#[test]
fn unit_a_cost_is_read_with_its_currency() {
    let mut state = working();
    let report = usage(json!({"used":1,"size":4,"cost":{"amount":0.05,"currency":"EUR"}}));
    updates::apply(&mut state, &report).unwrap();
    let usage = state.usage.unwrap();
    assert_eq!(
        usage.cost,
        Some(Cost {
            amount: "0.05".into(),
            currency: "EUR".into()
        })
    );
    assert_eq!(usage.percent(), 25);
}

#[test]
fn unit_the_percentage_rounds_down() {
    let usage = |used| ContextUsage {
        used,
        size: 200_000,
        cost: None,
    };
    assert_eq!(usage(53_000).percent(), 26);
    assert_eq!(usage(159_999).percent(), 79);
    assert_eq!(usage(200_000).percent(), 100);
}
