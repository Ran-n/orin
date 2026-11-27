// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/27 00:32:27.146071
//+ Revised: 	2026/11/27 00:32:27.146071
// -----------------------------------------------------------------------------

//! The agent's plan: one past the steps Orin keeps is skipped, not the end of the session, and each
//! step's text is cut as labels are.

use super::*;
use crate::{limits, state::MAX_PLAN_ENTRIES};

fn plan(entries: Value) -> Value {
    json!({"sessionId":"session","update":{"sessionUpdate":"plan","entries":entries}})
}

#[test]
fn regression_a_plan_past_the_steps_kept_is_skipped_not_the_end_of_the_session() {
    // It was a plain error, which ended the session as a broken adapter would.
    let mut state = working();
    let oversized: Vec<_> = (0..=MAX_PLAN_ENTRIES)
        .map(|index| json!({"content": index.to_string()}))
        .collect();
    assert!(updates::apply_or_skip(&mut state, &plan(json!(oversized))).is_ok());
    assert!(state.plan.is_empty(), "nothing of it is kept");
}

#[test]
fn regression_a_plan_steps_text_is_cut_as_labels_are() {
    // It was kept whole, unlike every other title or status.
    let mut state = working();
    let long = "x".repeat(limits::MAX_LABEL_BYTES * 2);
    updates::apply(&mut state, &plan(json!([{ "content": long }]))).unwrap();
    assert_eq!(state.plan[0].content, limits::label(&long));
}
