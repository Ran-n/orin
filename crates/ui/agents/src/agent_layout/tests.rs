/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/18 00:13:04.685877
+ Revised: 	2026/12/27 04:03:56.445180
*/

//! The words the folded conversation is drawn with.

use super::{
    conversation::empty_note,
    reasoning::{Thinking, thought_label},
    tool_words::{call_kind, opens_by_default, title_after_kind},
};
use crate::agent_details::shown_path;
use orin_agents::{AgentMessage, AgentStatus, MessageRole, ToolCall};
use orin_i18n::{Language, within};
use std::path::Path;
use std::time::{Duration, SystemTime};

fn call(kind: &str, title: &str) -> ToolCall {
    ToolCall {
        kind: kind.to_owned(),
        title: title.to_owned(),
        ..ToolCall::default()
    }
}

#[test]
fn unit_reasoning_reads_how_long_it_took() {
    let mut thought = AgentMessage::new(MessageRole::Thought, "weighing it");
    assert_eq!(thought_label(&thought, Thinking::Ongoing), "Thinking…");
    assert_eq!(
        thought_label(&thought, Thinking::Ended),
        "Thought",
        "untimed reasoning still has a line"
    );
    let started = SystemTime::UNIX_EPOCH + Duration::from_secs(100);
    thought.started = Some(started);
    thought.finished = Some(started + Duration::from_millis(3_600));
    assert_eq!(thought_label(&thought, Thinking::Ended), "Thought for 4s");
}

#[test]
fn regression_an_empty_conversation_only_asks_for_a_task_it_can_take() {
    let task = empty_note(AgentStatus::Ready);
    for status in [
        AgentStatus::Starting,
        AgentStatus::AuthRequired,
        AgentStatus::Failed,
        AgentStatus::Stopped,
    ] {
        assert_ne!(empty_note(status), task, "{status:?}");
    }
}

#[test]
fn unit_a_title_loses_the_tool_name_it_repeats() {
    assert_eq!(title_after_kind(&call("read", "Read src/a.rs")), "src/a.rs");
    assert_eq!(
        title_after_kind(&call("execute", "cargo test")),
        "cargo test"
    );
    assert_eq!(title_after_kind(&call("", "Bash ls -la")), "ls -la");
    assert_eq!(
        title_after_kind(&call("read", "Read")),
        "Read",
        "nothing else to show"
    );
}

#[test]
fn unit_commands_and_changes_open_and_reads_stay_folded() {
    for kind in ["execute", "edit", "delete", "move", "other", ""] {
        assert!(opens_by_default(&call(kind, "x")), "{kind}");
    }
    for kind in ["read", "search", "fetch", "think"] {
        assert!(!opens_by_default(&call(kind, "x")), "{kind}");
    }
}

#[test]
fn unit_a_path_in_the_project_is_shown_relative_to_it() {
    let root = Path::new("/work/project");
    assert_eq!(
        shown_path(Path::new("/work/project/src/a.rs"), root),
        "src/a.rs"
    );
    assert_eq!(
        shown_path(Path::new("/elsewhere/b.rs"), root),
        "/elsewhere/b.rs"
    );
}

#[test]
fn regression_a_path_spelled_without_the_verbatim_prefix_is_still_relative() {
    // The agent reported C:\…\fixture\src/main.rs for the root \\?\C:\…\fixture, and the
    // conversation showed the whole path.
    let root = Path::new(r"\\?\C:\work\fixture");
    let reported = Path::new(r"C:\work\fixture\src/main.rs");
    assert_eq!(shown_path(reported, root), "src/main.rs");
}

#[test]
fn unit_a_call_is_named_by_its_kind_or_its_first_word() {
    assert_eq!(call_kind(&call("execute", "Run the tests")), "Execute");
    assert_eq!(call_kind(&call("", "bash cargo test")), "Bash");
    assert_eq!(call_kind(&call("", "")), "Tool");
}

#[test]
fn unit_a_call_is_named_in_the_language_in_use_and_its_title_still_loses_the_agents_word() {
    within(Language::Galician, || {
        let read = call("read", "Read src/a.rs");
        assert_eq!(call_kind(&read), "Ler");
        assert_eq!(title_after_kind(&read), "src/a.rs");
        assert_eq!(call_kind(&call("", "bash cargo test")), "Bash");
    });
}

#[test]
fn regression_a_path_with_forward_slashes_under_a_backslashed_root_is_still_relative() {
    // The fixture reported C:/…/fixture/src/main.rs for the root C:\…\fixture, and every tool
    // line and diff showed the whole temporary path.
    let root = Path::new(r"\\?\C:\work\fixture");
    let reported = Path::new("C:/work/fixture/src/main.rs");
    assert_eq!(shown_path(reported, root), "src/main.rs");
    assert_eq!(
        shown_path(Path::new("C:/work/fixture-old/a.rs"), root),
        "C:/work/fixture-old/a.rs",
        "a sibling whose name starts with the root's is not inside it"
    );
}

#[cfg(windows)]
#[test]
fn unit_a_drive_letter_in_the_other_case_names_the_same_folder() {
    let root = Path::new(r"C:\work\fixture");
    assert_eq!(shown_path(Path::new(r"c:\work\fixture\a.rs"), root), "a.rs");
}
