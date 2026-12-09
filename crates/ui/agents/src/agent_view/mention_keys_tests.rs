// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/30 05:41:50.771672
//+ Revised: 	2026/11/30 05:41:50.771672
// -----------------------------------------------------------------------------

//! `@` mentions from the keyboard: `@` opens the project's files, Tab picks, a path with a space
//! is quoted, Escape closes the menu and Enter then sends, and only real files become links.

use super::{AgentView, component_tests::snapshot, queue::Draft};
use crate::test_session::session;
use gpui::{Entity, TestAppContext, VisualTestContext};
use orin_agents::AgentStatus;
use std::{
    fs,
    sync::{Arc, Mutex},
};
use tempfile::TempDir;

/// A conversation over a project with `src/app.rs`, `src/apple.rs` and `docs/my notes.md`.
fn conversation(cx: &mut TestAppContext) -> (Entity<AgentView>, TempDir, &mut VisualTestContext) {
    let project = TempDir::new().unwrap();
    let root = project.path();
    fs::create_dir_all(root.join("src")).unwrap();
    fs::create_dir_all(root.join("docs")).unwrap();
    fs::write(root.join("src/app.rs"), "").unwrap();
    fs::write(root.join("src/apple.rs"), "").unwrap();
    fs::write(root.join("docs/my notes.md"), "").unwrap();
    let session = Arc::new(Mutex::new(session()));
    let folder = root.to_owned();
    let (view, cx) =
        cx.add_window_view(|_, cx| AgentView::new(session, folder, Default::default(), cx));
    view.update(cx, |view, cx| {
        view.take_snapshot(snapshot(AgentStatus::Working));
        cx.notify();
    });
    (view, project, cx)
}

fn type_in(view: &Entity<AgentView>, text: &str, cx: &mut VisualTestContext) {
    let focus = view.read_with(cx, |view, cx| view.composer.read(cx).focus.clone());
    cx.update(|window, _| window.focus(&focus));
    cx.simulate_input(text);
    cx.run_until_parked();
}

fn paths(view: &Entity<AgentView>, cx: &mut VisualTestContext) -> Option<Vec<String>> {
    view.read_with(cx, |view, cx| view.mention_paths(cx))
}

fn draft(view: &Entity<AgentView>, cx: &mut VisualTestContext) -> String {
    view.read_with(cx, |view, cx| {
        view.composer.read(cx).buffer().text().to_owned()
    })
}

#[gpui::test]
fn component_at_opens_the_file_menu_and_tab_picks(cx: &mut TestAppContext) {
    let (view, _project, cx) = conversation(cx);
    type_in(&view, "see @", cx);
    let listed = paths(&view, cx).unwrap();
    assert!(listed.contains(&"src/".to_owned()) && listed.contains(&"src/app.rs".to_owned()));
    type_in(&view, "app", cx);
    assert_eq!(paths(&view, cx).unwrap(), ["src/app.rs", "src/apple.rs"]);
    cx.simulate_keystrokes("down tab");
    assert_eq!(
        draft(&view, cx),
        "see @src/apple.rs ",
        "picked, with a space"
    );
    assert_eq!(paths(&view, cx), None, "closed once picked");
}

#[gpui::test]
fn component_a_path_with_a_space_is_quoted(cx: &mut TestAppContext) {
    let (view, _project, cx) = conversation(cx);
    type_in(&view, "@notes", cx);
    assert_eq!(paths(&view, cx).unwrap(), ["docs/my notes.md"]);
    cx.simulate_keystrokes("enter");
    assert_eq!(draft(&view, cx), "@\"docs/my notes.md\" ");
}

#[gpui::test]
fn component_escape_closes_and_enter_sends(cx: &mut TestAppContext) {
    let (view, _project, cx) = conversation(cx);
    type_in(&view, "@src/app.rs", cx);
    assert!(paths(&view, cx).is_some());
    cx.simulate_keystrokes("escape");
    assert_eq!(paths(&view, cx), None);
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    let queued: Vec<String> = view.read_with(cx, |view, _| {
        view.queue
            .messages()
            .map(|draft| draft.text.clone())
            .collect()
    });
    assert_eq!(
        queued,
        ["@src/app.rs"],
        "sent (queued while the agent works)"
    );
}

#[gpui::test]
fn component_an_unknown_mention_is_sent_as_text_only(cx: &mut TestAppContext) {
    let (view, _project, cx) = conversation(cx);
    let prompt = view.read_with(cx, |view, _| {
        view.prompt_of(Draft {
            text: "fix @missing.rs and @src/app.rs".into(),
            images: Vec::new(),
            context: None,
        })
    });
    assert_eq!(
        prompt.text, "fix @missing.rs and @src/app.rs",
        "the text is kept"
    );
    let names: Vec<&str> = prompt.links.iter().map(|link| link.name.as_str()).collect();
    assert_eq!(names, ["src/app.rs"]);
}

#[gpui::test]
fn component_a_change_on_disk_is_read_again(cx: &mut TestAppContext) {
    let (view, project, cx) = conversation(cx);
    type_in(&view, "@new", cx);
    assert_eq!(paths(&view, cx).unwrap(), Vec::<String>::new());
    fs::write(project.path().join("new.rs"), "").unwrap();
    view.update(cx, |view, cx| view.project_files_changed(cx));
    cx.run_until_parked();
    assert_eq!(paths(&view, cx).unwrap(), ["new.rs"]);
}

#[gpui::test]
fn component_files_that_cannot_be_read_say_why(cx: &mut TestAppContext) {
    let (view, project, cx) = conversation(cx);
    view.update(cx, |view, _| view.root = project.path().join("gone"));
    type_in(&view, "@", cx);
    let shown = view.read_with(cx, |view, cx| match view.mention_rows(cx) {
        Some(super::mention_menu::MentionRows::Failed(error)) => error.to_owned(),
        _ => String::new(),
    });
    assert!(!shown.is_empty(), "the error is shown, not an empty list");
}
