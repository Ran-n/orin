// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 16:03:24.718015
//+ Revised: 	2026/11/25 19:51:03.166934
// -----------------------------------------------------------------------------

//! A tool call's IN and OUT rows: the command picked from its input, the output from its
//! result or the text shown for it, and output past six lines collapsed until expanded.

use super::tool_text::{
    COLLAPSED_CHARS, COLLAPSED_LINES, Fold, Hidden, collapse, relative_to, tool_input, tool_output,
};
use orin_agents::ToolCall;
use serde_json::json;

fn call(
    input: Option<serde_json::Value>,
    output: Option<serde_json::Value>,
    content: &[&str],
) -> ToolCall {
    ToolCall {
        raw_input: input,
        raw_output: output,
        content: content.iter().map(|text| (*text).to_owned()).collect(),
        ..ToolCall::default()
    }
}

/// The IN row of `tool` with no project open.
fn input_of(tool: ToolCall) -> Option<String> {
    tool_input(&tool, std::path::Path::new(""))
}

#[test]
fn unit_the_input_row_shows_the_command_or_the_input() {
    assert_eq!(
        input_of(call(Some(json!({"command": "cargo test"})), None, &[])).as_deref(),
        Some("cargo test")
    );
    assert_eq!(
        input_of(call(Some(json!({"command": ["git", "status"]})), None, &[])).as_deref(),
        Some("git status")
    );
    assert_eq!(
        input_of(call(Some(json!({"path": "src/main.rs"})), None, &[])).as_deref(),
        Some("src/main.rs")
    );
    assert_eq!(
        input_of(call(Some(json!({"query": "x"})), None, &[])).as_deref(),
        Some(r#"{"query":"x"}"#)
    );
    for empty in [None, Some(json!(null)), Some(json!({})), Some(json!("  "))] {
        assert_eq!(input_of(call(empty.clone(), None, &[])), None, "{empty:?}");
    }
}

#[test]
fn unit_the_output_row_prefers_the_result_then_the_shown_text() {
    assert_eq!(
        tool_output(&call(None, Some(json!({"stdout": "ok\n"})), &["shown"])).as_deref(),
        Some("ok")
    );
    assert_eq!(
        tool_output(&call(None, Some(json!("plain")), &[])).as_deref(),
        Some("plain")
    );
    assert_eq!(
        tool_output(&call(None, None, &["one", "two"])).as_deref(),
        Some("one\ntwo")
    );
    assert_eq!(tool_output(&call(None, None, &[])), None);
}

#[test]
fn unit_output_past_six_lines_is_collapsed_until_expanded() {
    let long: String = (1..=10)
        .map(|line| format!("line {line}"))
        .collect::<Vec<_>>()
        .join("\n");
    let (shown, hidden) = collapse(&long, Fold::Collapsed);
    assert_eq!(shown.lines().count(), COLLAPSED_LINES);
    assert_eq!(hidden, Hidden::Lines(10 - COLLAPSED_LINES));
    assert_eq!(
        collapse(&long, Fold::Expanded),
        (long.clone(), Hidden::Nothing)
    );
    let short = "a\nb\nc\nd\ne\nf";
    assert_eq!(
        collapse(short, Fold::Collapsed),
        (short.to_owned(), Hidden::Nothing),
        "exactly six lines stay whole"
    );
}

#[test]
fn regression_one_long_line_is_collapsed_too() {
    // A result of one line of JSON used to be drawn whole, whatever its length.
    let long = "ñ".repeat(COLLAPSED_CHARS + 1);
    let (shown, hidden) = collapse(&long, Fold::Collapsed);
    assert_eq!(shown.chars().count(), COLLAPSED_CHARS + 1);
    assert!(shown.ends_with('…'));
    assert_eq!(hidden, Hidden::Text);
    assert_eq!(
        collapse(&long, Fold::Expanded),
        (long.clone(), Hidden::Nothing)
    );
    let exact = "x".repeat(COLLAPSED_CHARS);
    assert_eq!(
        collapse(&exact, Fold::Collapsed),
        (exact.clone(), Hidden::Nothing)
    );
}

#[test]
fn unit_what_is_hidden_is_said_in_words() {
    assert_eq!(Hidden::Nothing.note(), None);
    assert_eq!(
        Hidden::Lines(1).note().as_deref(),
        Some("1 more line · click to show")
    );
    assert_eq!(
        Hidden::Lines(4).note().as_deref(),
        Some("4 more lines · click to show")
    );
    assert!(Hidden::Text.note().is_some());
}

#[test]
fn regression_an_empty_field_does_not_hide_what_a_command_said() {
    // A failed command's OUT row was missing: its empty stdout was taken for its output.
    let failed = json!({"stdout": "", "stderr": "error: no such file", "exit_code": 1});
    assert_eq!(
        tool_output(&call(None, Some(failed), &[])).as_deref(),
        Some("error: no such file")
    );
    let both = json!({"stdout": "built", "stderr": "1 warning"});
    assert_eq!(
        tool_output(&call(None, Some(both), &[])).as_deref(),
        Some("built\n1 warning")
    );
    let quiet = json!({"stdout": "", "stderr": null});
    assert_eq!(
        tool_output(&call(None, Some(quiet), &["shown"])).as_deref(),
        Some("shown")
    );
    assert_eq!(
        tool_output(&call(None, Some(json!({"exit_code": 0})), &[])).as_deref(),
        Some(r#"{"exit_code":0}"#)
    );
}

#[test]
fn regression_a_result_of_blocks_reads_as_their_text() {
    let blocks = json!([{"type": "text", "text": "one"}, {"type": "text", "text": "two"}]);
    assert_eq!(
        tool_output(&call(None, Some(blocks.clone()), &[])).as_deref(),
        Some("one\ntwo")
    );
    assert_eq!(
        tool_output(&call(None, Some(json!({"content": blocks})), &[])).as_deref(),
        Some("one\ntwo")
    );
    let image = json!([{"type": "image", "data": "AAAA"}]);
    assert_eq!(
        tool_output(&call(None, Some(image.clone()), &[])),
        Some(image.to_string())
    );
}

#[test]
fn regression_a_search_shows_what_it_looks_for() {
    // Its folder used to be shown instead.
    let input = json!({"pattern": "fn main", "path": "src"});
    assert_eq!(
        input_of(call(Some(input), None, &[])).as_deref(),
        Some("fn main in src")
    );
    assert_eq!(
        input_of(call(Some(json!({"pattern": "*.rs"})), None, &[])).as_deref(),
        Some("*.rs")
    );
}

#[test]
fn unit_paths_inside_the_project_are_shown_relative_to_it() {
    let root = std::path::Path::new(r"C:\work\demo");
    let text = r"C:\work\demo\src/main.rs and C:\work\demo/README.md, not C:\work\other\x.rs";
    assert_eq!(
        relative_to(text, root),
        r"src/main.rs and README.md, not C:\work\other\x.rs"
    );
    let verbatim = std::path::Path::new(r"\\?\C:\work\demo");
    assert_eq!(relative_to(r"C:\work\demo\a.rs", verbatim), "a.rs");
    assert_eq!(
        relative_to("nothing here", std::path::Path::new("")),
        "nothing here"
    );
}

#[test]
fn regression_only_whole_paths_inside_the_project_are_shortened() {
    // `rm -rf D:\proj\` was shown as `rm -rf `, and another folder's path lost its middle: not
    // the command being approved.
    let windows = std::path::Path::new(r"D:\proj");
    let unix = std::path::Path::new("/srv/app");
    for (text, root) in [
        (r"rm -rf D:\proj\", windows),
        (r"rm -rf D:\proj\ D:\other", windows),
        (r"rm -rf D:\proj\*", windows),
        (r"del xD:\proj\a", windows),
        ("cp /mnt/bk/srv/app/x y", unix),
        (r#"cp "$HOME"/srv/app/x y"#, unix),
        ("rm -rf '/srv/app/'", unix),
    ] {
        assert_eq!(relative_to(text, root), text);
    }
}

#[test]
fn unit_a_path_is_shortened_wherever_a_path_can_start() {
    let root = std::path::Path::new("/srv/app");
    for (text, shown) in [
        ("cat /srv/app/a /srv/app/b", "cat a b"),
        ("cat \"/srv/app/a b\"", "cat \"a b\""),
        ("--out=/srv/app/a", "--out=a"),
        ("(/srv/app/a)", "(a)"),
        ("error:/srv/app/a", "error:a"),
        ("[\"/srv/app/a\",'/srv/app/b']", "[\"a\",'b']"),
        ("one\n/srv/app/.env", "one\n.env"),
    ] {
        assert_eq!(relative_to(text, root), shown);
    }
}

#[test]
fn regression_a_command_is_shown_as_it_runs() {
    // It may run in another folder, or go on with a variable: without the project's folder, the
    // row named another command than the one being approved.
    let root = std::path::Path::new("/srv/app");
    for command in [
        "cd /tmp/scratch && rm -rf /srv/app/src",
        "rm -rf /srv/app/$DIR",
    ] {
        for field in ["command", "cmd"] {
            let call = call(Some(json!({field: command})), None, &[]);
            assert_eq!(tool_input(&call, root).as_deref(), Some(command));
        }
    }
}

#[test]
fn unit_a_path_or_a_search_is_shown_from_the_project() {
    let root = std::path::Path::new("/srv/app");
    let read = call(Some(json!({"path": "/srv/app/src/a.rs"})), None, &[]);
    assert_eq!(tool_input(&read, root).as_deref(), Some("src/a.rs"));
    let search = json!({"pattern": "fn main", "path": "/srv/app/src"});
    assert_eq!(
        tool_input(&call(Some(search), None, &[]), root).as_deref(),
        Some("fn main in src")
    );
}
