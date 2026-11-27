// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 12:25:38.811193
//+ Revised: 	2026/11/25 19:51:03.055556
// -----------------------------------------------------------------------------

//! What an approval request says a call would touch, and how paths and statuses are shown.

use super::*;
use std::path::PathBuf;

fn tool(input: Option<serde_json::Value>, locations: &[&str], diffs: &[&str]) -> ToolCall {
    ToolCall {
        raw_input: input,
        locations: locations.iter().map(PathBuf::from).collect(),
        diff_paths: diffs.iter().map(PathBuf::from).collect(),
        ..ToolCall::default()
    }
}

#[test]
fn unit_approval_details_show_the_command_and_each_file_once() {
    let details = tool_details(
        &tool(
            Some(serde_json::json!({"command": "cargo test\n\nrm -rf target"})),
            &["src\\main.rs"],
            &["src/main.rs", "README.md"],
        ),
        Path::new(""),
    );
    assert_eq!(
        details,
        [
            "$ cargo test",
            "$ rm -rf target",
            "src/main.rs",
            "README.md"
        ]
    );
    let argv = tool_details(
        &tool(
            Some(serde_json::json!({"command": ["git", "push", 7]})),
            &[],
            &[],
        ),
        Path::new(""),
    );
    assert_eq!(argv, ["$ git push 7"]);
}

#[test]
fn regression_a_command_in_the_other_field_is_shown_for_approval() {
    // The conversation showed it, the request to approve it didn't.
    let call = tool(Some(serde_json::json!({"cmd": "rm -rf target"})), &[], &[]);
    assert_eq!(tool_details(&call, Path::new("")), ["$ rm -rf target"]);
    assert_eq!(
        tool_text::tool_input(&call, Path::new("")).as_deref(),
        Some("rm -rf target")
    );
}

#[test]
fn unit_approval_details_are_empty_when_the_agent_reports_nothing() {
    let root = Path::new("");
    assert!(tool_details(&tool(None, &[], &[]), root).is_empty());
    let number = tool(Some(serde_json::json!({"command": 3})), &[], &[]);
    assert!(tool_details(&number, root).is_empty());
    let text = tool(Some(serde_json::json!("text")), &[], &[]);
    assert!(tool_details(&text, root).is_empty());
}

#[test]
fn unit_approval_details_are_bounded() {
    let many: Vec<String> = (0..40).map(|index| format!("file-{index}.rs")).collect();
    let names: Vec<&str> = many.iter().map(String::as_str).collect();
    let details = tool_details(&tool(None, &names, &[]), Path::new(""));
    assert_eq!(details.len(), MAX_DETAIL_LINES + 1);
    assert_eq!(details.last().unwrap(), "… and 28 more");

    let long = "ñ".repeat(MAX_DETAIL_CHARS + 50);
    let details = tool_details(
        &tool(Some(serde_json::json!({"command": long})), &[], &[]),
        Path::new(""),
    );
    // "$ " plus the kept characters plus the ellipsis; cut on a character, not a byte.
    assert_eq!(details[0].chars().count(), MAX_DETAIL_CHARS + 1);
    assert!(details[0].ends_with('…'));
}

#[test]
fn unit_paths_inside_the_project_are_shown_relative_to_it() {
    let root = std::env::temp_dir().join("orin-project");
    let inside = root.join("src").join("main.rs");
    assert_eq!(shown_path(&inside, &root), "src/main.rs");
    // The root itself, a path outside it, and an unknown root are shown whole.
    assert_eq!(
        shown_path(&root, &root),
        root.display().to_string().replace('\\', "/")
    );
    let outside = std::env::temp_dir().join("elsewhere").join("notes.md");
    assert!(shown_path(&outside, &root).ends_with("elsewhere/notes.md"));
    assert_eq!(
        shown_path(Path::new("src/lib.rs"), Path::new("")),
        "src/lib.rs"
    );
    // A sibling whose name merely starts with the root's is not inside it.
    let sibling = std::env::temp_dir().join("orin-project-old").join("a.rs");
    assert!(shown_path(&sibling, &root).ends_with("orin-project-old/a.rs"));
}

#[test]
fn unit_every_status_has_a_mark_and_unknown_ones_read_as_pending() {
    assert_eq!(status_mark("completed").0, Icon::Check);
    assert_eq!(status_mark("failed").0, Icon::Error);
    assert_eq!(status_mark("in_progress").0, Icon::Working);
    assert_eq!(status_mark("pending").0, Icon::Pending);
    assert_eq!(status_mark("something new").0, Icon::Pending);
    assert_eq!(tool_label("completed"), "Done");
    assert_eq!(tool_label(STOPPED), "Stopped before it finished");
    assert_eq!(tool_label("something new"), "Activity");
}
