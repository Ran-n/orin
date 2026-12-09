// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/30 05:41:49.953305
//+ Revised: 	2026/11/30 05:41:49.953305
// -----------------------------------------------------------------------------

//! Files mentioned with `@` reach a real adapter process as `resource_link` blocks after the text.

use super::support::{ready, spawn, wait};
use orin_agents::{
    AgentStatus, Prompt,
    mentions::{self, Lines, SelectedLines},
};
use serde_json::Value;
use std::{fs, path::Path};

/// A project with a file in a folder and one whose name holds a space.
fn project(root: &Path) {
    fs::create_dir(root.join("src")).unwrap();
    fs::write(root.join("src/app.rs"), "fn main() {}\n").unwrap();
    fs::write(root.join("my notes.md"), "notes\n").unwrap();
}

/// The content blocks of the first message the adapter received.
fn first_prompt(root: &Path) -> Vec<Value> {
    let prompt = fs::read_to_string(root.join("wire.jsonl"))
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str::<Value>(line).unwrap())
        .find(|frame| frame["method"] == "session/prompt")
        .unwrap();
    prompt["params"]["prompt"].as_array().unwrap().clone()
}

#[test]
fn integration_each_mentioned_file_reaches_the_adapter_as_a_link() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    project(root);
    let mut session = spawn("normal", root);
    ready(&session);
    let text = "Read @src/app.rs and @\"my notes.md\", not @missing.rs";
    let links = mentions::links(root, text);
    session
        .send(Prompt {
            links,
            ..Prompt::text(text)
        })
        .unwrap();
    wait(&session, |state| {
        state.status == AgentStatus::Ready && state.messages.len() >= 2
    });
    assert_links(&first_prompt(root), text);
    session.stop().unwrap();
}

/// The text block, then one link per file mentioned that exists, with `file:` URLs.
fn assert_links(blocks: &[Value], text: &str) {
    assert_eq!(blocks[0], serde_json::json!({"type":"text","text":text}));
    let named: Vec<(&str, &str)> = blocks[1..]
        .iter()
        .map(|block| {
            (
                block["type"].as_str().unwrap(),
                block["name"].as_str().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        named,
        [
            ("resource_link", "src/app.rs"),
            ("resource_link", "my notes.md")
        ]
    );
    let uris: Vec<&str> = blocks[1..]
        .iter()
        .map(|block| block["uri"].as_str().unwrap())
        .collect();
    assert!(
        uris.iter().all(|uri| uri.starts_with("file:///")),
        "{uris:?}"
    );
    assert!(uris[1].ends_with("/my%20notes.md"));
}

/// Lines 1–1 of `src/app.rs` as the message box sends them.
fn selection() -> SelectedLines {
    SelectedLines {
        name: "src/app.rs".into(),
        lines: Lines::new(1, 1).unwrap(),
        text: "fn main() {}".into(),
    }
}

/// Send "Why?" with the open file's link and the selection as `prompt_embedded` allows, then
/// the content blocks the adapter received.
fn send_with_selection(mode: &str, root: &Path) -> (bool, Vec<Value>) {
    let mut session = spawn(mode, root);
    let embedded = ready(&session).prompt_embedded;
    let selected = selection();
    let mut prompt = Prompt {
        links: vec![mentions::link_to(root, "src/app.rs").unwrap()],
        ..Prompt::text("Why?")
    };
    if embedded {
        let uri = mentions::link_to(root, &selected.mention()).unwrap().uri;
        prompt.embedded.push(mentions::EmbeddedText {
            uri,
            text: selected.text.clone(),
        });
    } else {
        prompt.quoted.push(selected.quoted());
    }
    session.send(prompt).unwrap();
    wait(&session, |state| {
        state.status == AgentStatus::Ready && state.messages.len() >= 2
    });
    session.stop().unwrap();
    (embedded, first_prompt(root))
}

#[test]
fn integration_an_agent_with_embedded_context_gets_the_selection_as_a_resource() {
    let directory = tempfile::tempdir().unwrap();
    project(directory.path());
    let (embedded, blocks) = send_with_selection("normal", directory.path());
    assert!(embedded, "the fixture says it takes embedded context");
    assert_eq!(blocks.len(), 3, "{blocks:?}");
    assert_eq!(blocks[1]["type"], "resource_link");
    assert_eq!(blocks[2]["type"], "resource");
    assert_eq!(blocks[2]["resource"]["text"], "fn main() {}");
    let uri = blocks[2]["resource"]["uri"].as_str().unwrap();
    assert!(uri.ends_with("/src/app.rs#L1"), "{uri}");
}

#[test]
fn integration_an_agent_without_embedded_context_gets_the_selection_quoted() {
    let directory = tempfile::tempdir().unwrap();
    project(directory.path());
    let (embedded, blocks) = send_with_selection("no-embedded", directory.path());
    assert!(!embedded);
    assert_eq!(blocks.len(), 3, "{blocks:?}");
    assert_eq!(blocks[2]["type"], "text");
    assert_eq!(
        blocks[2]["text"],
        "Selected line 1 of src/app.rs:\n\n```\nfn main() {}\n```"
    );
}

#[test]
fn integration_embedded_text_is_refused_by_an_agent_that_takes_none() {
    let directory = tempfile::tempdir().unwrap();
    project(directory.path());
    let mut session = spawn("no-embedded", directory.path());
    ready(&session);
    let error = session
        .send(Prompt {
            embedded: vec![mentions::EmbeddedText {
                uri: "file:///x#L1".into(),
                text: "x".into(),
            }],
            ..Prompt::text("Why?")
        })
        .unwrap_err();
    assert!(
        error.to_string().contains("doesn't take file text"),
        "{error}"
    );
    assert_eq!(
        session.snapshot().status,
        AgentStatus::Ready,
        "nothing was sent"
    );
    session.stop().unwrap();
}
