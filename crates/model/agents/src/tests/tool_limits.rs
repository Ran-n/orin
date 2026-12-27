/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/23 17:00:38.384567
+ Revised: 	2026/12/27 03:43:38.406464
*/

//! How much of one tool call is kept: its output, its labels, and the files it names.

use super::*;
use crate::{limits::MAX_OUTPUT_BYTES, texts::conversation::cut_mark};

/// One content entry of text, as an adapter sends a result.
fn text(text: &str) -> Value {
    json!({"type":"content","content":{"type":"text","text":text}})
}

#[test]
fn regression_long_output_is_cut_instead_of_ending_the_conversation() {
    // One large file or screenshot, kept twice, used to be past the whole conversation's limit.
    let mut state = working();
    let huge = "x".repeat(2 * 1_024 * 1_024);
    updates::tool_update(
        &mut state,
        &json!({"toolCallId":"read","rawInput":{"path":huge},"rawOutput":{"exit":0,"stdout":huge}}),
    )
    .unwrap();
    let call = &state.tool_calls[0];
    assert!(call.shortened);
    let output = call.raw_output.as_ref().unwrap();
    assert_eq!(output["exit"], 0, "short fields are kept");
    assert!(output["stdout"].as_str().unwrap().ends_with(cut_mark()));
    let kept = call.raw_input.as_ref().unwrap().to_string().len() + output.to_string().len();
    assert!(kept <= 2 * MAX_OUTPUT_BYTES + 1_024, "{kept}");
}

#[test]
fn unit_content_is_kept_up_to_one_limit_across_its_entries() {
    let mut state = working();
    let half = "x".repeat(MAX_OUTPUT_BYTES / 2);
    let entries = [text(&half), text(&half), text("y"), text("z")];
    updates::tool_update(&mut state, &json!({"toolCallId":"run","content":entries})).unwrap();
    let call = &state.tool_calls[0];
    assert_eq!(call.content.len(), 3);
    assert_eq!(call.content[2], cut_mark());
    assert!(call.shortened);
    let whole = [text(&half), text(&half)];
    updates::tool_update(&mut state, &json!({"toolCallId":"exact","content":whole})).unwrap();
    assert!(!state.tool_calls[1].shortened, "exactly the limit fits");
}

#[test]
fn regression_a_result_sent_as_text_and_as_raw_output_is_kept_once() {
    let mut state = working();
    updates::tool_update(
        &mut state,
        &json!({"toolCallId":"run","rawOutput":"done","content":[text("done")]}),
    )
    .unwrap();
    assert_eq!(state.tool_calls[0].raw_output, None);
    // The text arrived first, the raw copy in a later update.
    updates::tool_update(&mut state, &json!({"toolCallId":"run","rawOutput":"done"})).unwrap();
    assert_eq!(state.tool_calls[0].raw_output, None);
    assert_eq!(state.tool_calls[0].content, ["done"]);
}

#[test]
fn unit_raw_output_is_kept_when_the_content_has_no_text() {
    let mut state = working();
    for (id, content) in [
        ("none", json!([])),
        ("terminal", json!([{"type":"terminal","terminalId":"t"}])),
        (
            "diff",
            json!([{"type":"diff","path":"a.rs","oldText":"","newText":"x"}]),
        ),
        ("blank", json!([text("  \n")])),
        (
            "image",
            json!([{"type":"content","content":{"type":"image","data":"AAAA"}}]),
        ),
    ] {
        let update = json!({"toolCallId":id,"rawOutput":"kept","content":content});
        updates::tool_update(&mut state, &update).unwrap();
        let kept = &state.tool_calls.last().unwrap().raw_output;
        assert_eq!(*kept, Some(json!("kept")), "{id}");
    }
}

#[test]
fn unit_labels_are_cut_and_ids_and_paths_too_long_are_refused() {
    let mut state = working();
    let long = "t".repeat(5_000);
    let update = json!({"toolCallId":"run","title":long,"status":long,"kind":long,
        "locations":[{"path":long},{"path":"a.rs"}]});
    updates::tool_update(&mut state, &update).unwrap();
    let call = &state.tool_calls[0];
    for cut in [&call.title, &call.status, &call.kind] {
        assert!(cut.len() < 2_000 && cut.ends_with(cut_mark()));
    }
    assert_eq!(call.locations, [std::path::PathBuf::from("a.rs")]);
    let overlong =
        json!({"sessionId":"session","update":{"sessionUpdate":"tool_call","toolCallId":long}});
    assert!(updates::apply(&mut state, &overlong).is_err());
    updates::apply_or_skip(&mut state, &overlong).unwrap();
    assert_eq!(state.tool_calls.len(), 1);
}

#[test]
fn regression_many_calls_cannot_grow_the_changed_files_without_end() {
    // Each path used to be compared with every known one, under the state lock the window polls.
    let mut state = working();
    let calls = updates::MAX_CHANGED_FILES / updates::MAX_TOOL_PATHS + 2;
    for call in 0..calls {
        let locations: Vec<_> = (0..updates::MAX_TOOL_PATHS)
            .map(|file| json!({"path": format!("/project/{call}/{file}.rs")}))
            .collect();
        let update = json!({"toolCallId":call.to_string(),"kind":"edit","status":"completed","locations":locations});
        updates::tool_update(&mut state, &update).unwrap();
        updates::tool_update(&mut state, &update).unwrap();
    }
    assert_eq!(state.changed_files.len(), updates::MAX_CHANGED_FILES);
    let unique: std::collections::HashSet<_> = state.changed_files.iter().collect();
    assert_eq!(unique.len(), state.changed_files.len(), "each file once");
}

#[test]
fn unit_a_long_diff_is_cut_within_the_call_budget() {
    let mut state = working();
    let long = "x".repeat(crate::limits::MAX_OUTPUT_BYTES);
    let update = json!({"toolCallId":"edit","kind":"edit","content":[
        {"type":"diff","path":"a.rs","oldText":long,"newText":long}]});
    updates::tool_update(&mut state, &update).unwrap();
    let diff = &state.tool_calls[0].diffs[0];
    assert!(diff.len() <= crate::limits::MAX_OUTPUT_BYTES + 2 * cut_mark().len());
    assert!(diff.old_text.ends_with(cut_mark()));
    assert!(diff.new_text.ends_with(cut_mark()));
    assert!(
        state.tool_calls[0].shortened,
        "a cut diff is noted as shortened"
    );
    assert!(diff.is_shortened());
}

#[test]
fn unit_a_diff_is_shortened_when_orin_cut_it_whatever_its_text_ends_with() {
    let shortened = |old: &str, new: &str| {
        let mut state = working();
        let diff = json!({"type":"diff","path":"a.rs","oldText":old,"newText":new});
        let update = json!({"toolCallId":"edit","kind":"edit","content":[diff]});
        updates::tool_update(&mut state, &update).unwrap();
        state.tool_calls[0].diffs[0].is_shortened()
    };
    let long = "x".repeat(MAX_OUTPUT_BYTES);
    assert!(shortened(&long, "b") && shortened("a", &long));
    assert!(!shortened("a", &format!("b{}", cut_mark())));
    // The language chosen when it was cut is no longer the one in use.
    assert!(orin_i18n::within(orin_i18n::Language::Galician, || {
        shortened("a", &long)
    }));
}

#[test]
fn regression_a_diff_whose_path_is_too_long_is_left_out_rather_than_cut() {
    // The path was cut with the mark, and clicking it opened a file that doesn't exist.
    let mut state = working();
    let long = format!("/{}.rs", "d".repeat(crate::limits::MAX_PATH_BYTES));
    let update = json!({"toolCallId":"edit","kind":"edit","content":[
        {"type":"diff","path":long,"oldText":"a","newText":"b"},
        {"type":"diff","path":"kept.rs","oldText":"a","newText":"b"},
        {"type":"diff","oldText":"a","newText":"b"}]});
    updates::tool_update(&mut state, &update).unwrap();
    let paths: Vec<_> = state.tool_calls[0]
        .diffs
        .iter()
        .map(|diff| diff.path.as_str())
        .collect();
    assert_eq!(paths, ["kept.rs"]);
}
