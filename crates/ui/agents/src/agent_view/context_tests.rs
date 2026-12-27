/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 04:04:10.784691
+ Revised: 	2026/12/27 04:04:10.784691
*/

//! The open file and its selected lines as a conversation sends them: the chip follows the open
//! document, its × leaves it out of one message, Settings › Agents can turn either off, a selection
//! too long to send goes as its line numbers, and Alt+K's mention lands at the caret.

use super::{AgentView, component_tests::snapshot, context::SendChoices, queue::Draft};
use crate::{
    agent_layout::context_chip::CONTEXT_CHIP, shell_data::OpenDocument, test_session::session,
};
use gpui::{Entity, ParentElement, Styled, TestAppContext, VisualTestContext};
use orin_agents::{AgentStatus, Prompt, mentions::MAX_SELECTION_BYTES};
use std::{
    fs,
    path::PathBuf,
    rc::Rc,
    sync::{Arc, Mutex},
};
use tempfile::TempDir;

/// A conversation, busy so a message queues, over a project with `src/app.rs` and `src/b.rs`.
fn conversation(cx: &mut TestAppContext) -> (Entity<AgentView>, TempDir, &mut VisualTestContext) {
    let project = TempDir::new().unwrap();
    fs::create_dir_all(project.path().join("src")).unwrap();
    fs::write(project.path().join("src/app.rs"), "fn main() {}\n").unwrap();
    fs::write(project.path().join("src/b.rs"), "").unwrap();
    let session = Arc::new(Mutex::new(session()));
    let folder = project.path().to_owned();
    let (view, cx) =
        cx.add_window_view(|_, cx| AgentView::new(session, folder, Default::default(), cx));
    view.update(cx, |view, cx| {
        view.take_snapshot(snapshot(AgentStatus::Working));
        cx.notify();
    });
    (view, project, cx)
}

/// `src/app.rs` open with lines 5–10 selected (their text `selected`, `None` when too long).
fn app_rs(selected: Option<&str>) -> OpenDocument {
    OpenDocument {
        path: PathBuf::from("src").join("app.rs"),
        lines: Some((5, 10)),
        selected: selected.map(str::to_owned),
    }
}

fn open(view: &Entity<AgentView>, document: Option<OpenDocument>, cx: &mut VisualTestContext) {
    view.update(cx, |view, cx| view.set_open_document(document, cx));
}

/// Whether the chip is drawn, after drawing the conversation.
fn chip_drawn(view: &Entity<AgentView>, cx: &mut VisualTestContext) -> bool {
    // The registry keeps what earlier frames drew; only this frame's controls count.
    view.read_with(cx, |view, _| view.controls.borrow_mut().clear());
    cx.draw(
        gpui::Point::default(),
        gpui::size(gpui::px(800.), gpui::px(600.)),
        |_, _| gpui::div().size_full().child(view.clone()),
    );
    view.read_with(cx, |view, _| {
        view.controls.borrow().contains_key(CONTEXT_CHIP)
    })
}

fn prompt(view: &Entity<AgentView>, cx: &mut VisualTestContext) -> Prompt {
    view.read_with(cx, |view, cx| {
        let draft = Draft {
            text: "why?".into(),
            ..view.draft(cx)
        };
        view.prompt_of(draft)
    })
}

#[gpui::test]
fn component_the_chip_follows_the_open_document(cx: &mut TestAppContext) {
    let (view, _project, cx) = conversation(cx);
    assert!(!chip_drawn(&view, cx), "no document, no chip");
    open(&view, Some(app_rs(Some("a\nb"))), cx);
    assert!(chip_drawn(&view, cx));
    let context = view
        .read_with(cx, |view, cx| view.sent_context(cx))
        .unwrap();
    assert_eq!(context.name, "src/app.rs");
    assert_eq!(context.selection.unwrap().0.label(), "lines 5–10");
    open(&view, None, cx);
    assert!(!chip_drawn(&view, cx), "closed, the chip goes");
}

#[gpui::test]
fn component_the_x_leaves_the_file_out_of_one_message(cx: &mut TestAppContext) {
    let (view, _project, cx) = conversation(cx);
    open(&view, Some(app_rs(None)), cx);
    view.update(cx, AgentView::leave_out_open_document);
    assert!(!chip_drawn(&view, cx));
    let focus = view.read_with(cx, |view, cx| view.composer.read(cx).focus.clone());
    cx.update(|window, _| window.focus(&focus));
    cx.simulate_input("first");
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    let queued = view.read_with(cx, |view, _| view.queue.messages().next().cloned());
    assert_eq!(queued.unwrap().context, None, "left out of this message");
    assert!(chip_drawn(&view, cx), "and back for the next one");
    view.update(cx, AgentView::leave_out_open_document);
    let other = OpenDocument {
        path: PathBuf::from("src/b.rs"),
        lines: None,
        selected: None,
    };
    open(&view, Some(other), cx);
    assert!(
        chip_drawn(&view, cx),
        "another document brings the chip back"
    );
}

#[gpui::test]
fn component_the_file_and_selection_go_embedded_or_quoted(cx: &mut TestAppContext) {
    let (view, _project, cx) = conversation(cx);
    open(&view, Some(app_rs(Some("let a = 1;"))), cx);
    view.update(cx, |view, _| view.snapshot.prompt_embedded = true);
    let embedded = prompt(&view, cx);
    assert_eq!(embedded.links.len(), 1);
    assert!(
        embedded.links[0].uri.ends_with("/src/app.rs"),
        "the file, whole"
    );
    assert_eq!(embedded.embedded.len(), 1);
    assert!(embedded.embedded[0].uri.ends_with("/src/app.rs#L5-10"));
    assert_eq!(embedded.embedded[0].text, "let a = 1;");
    view.update(cx, |view, _| view.snapshot.prompt_embedded = false);
    let quoted = prompt(&view, cx);
    assert!(quoted.embedded.is_empty());
    assert_eq!(
        quoted.quoted,
        ["Selected lines 5–10 of src/app.rs:\n\n```\nlet a = 1;\n```"]
    );
}

#[gpui::test]
fn component_with_both_settings_off_nothing_extra_is_sent(cx: &mut TestAppContext) {
    let (view, _project, cx) = conversation(cx);
    open(&view, Some(app_rs(Some("let a = 1;"))), cx);
    view.update(cx, |view, _| {
        view.context.setting = Rc::new(|_| SendChoices {
            open_file: false,
            selection: false,
        })
    });
    assert!(!chip_drawn(&view, cx));
    let sent = prompt(&view, cx);
    assert!(sent.links.is_empty() && sent.embedded.is_empty() && sent.quoted.is_empty());
    view.update(cx, |view, _| {
        view.context.setting = Rc::new(|_| SendChoices {
            open_file: false,
            selection: true,
        })
    });
    let selection_only = prompt(&view, cx);
    assert!(selection_only.links.is_empty(), "the file isn't linked");
    assert_eq!(selection_only.quoted.len(), 1, "the selection still goes");
}

#[gpui::test]
fn component_a_selection_over_64_kib_sends_only_its_line_numbers(cx: &mut TestAppContext) {
    let (view, _project, cx) = conversation(cx);
    // The workspace keeps no text past the limit; a 65 KiB selection arrives without it.
    const { assert!(65 * 1_024 > MAX_SELECTION_BYTES) };
    open(&view, Some(app_rs(None)), cx);
    let context = view
        .read_with(cx, |view, cx| view.sent_context(cx))
        .unwrap();
    assert!(context.too_long());
    assert!(chip_drawn(&view, cx));
    assert!(
        crate::texts::message_box::selection_too_long()
            .starts_with("The selection is too long to send")
    );
    view.update(cx, |view, _| view.snapshot.prompt_embedded = true);
    let sent = prompt(&view, cx);
    assert!(
        sent.embedded.is_empty() && sent.quoted.is_empty(),
        "no text"
    );
    let uris: Vec<&str> = sent.links.iter().map(|link| link.uri.as_str()).collect();
    assert_eq!(uris.len(), 2, "{uris:?}");
    assert!(uris[1].ends_with("/src/app.rs#L5-10"), "{uris:?}");
}

#[gpui::test]
fn component_a_mention_lands_at_the_caret_and_takes_the_keyboard(cx: &mut TestAppContext) {
    let (view, _project, cx) = conversation(cx);
    view.update(cx, |view, cx| view.set_draft_text("fix".into(), cx));
    view.update_in(cx, |view, window, cx| {
        view.composer.update(cx, |editor, _| {
            let end = editor.buffer().text().len();
            editor.buffer_mut().set_selection(end..end).unwrap();
        });
        view.insert_mention("src/app.rs#5-10", window, cx);
    });
    let (text, focused) = view.read_with(cx, |view, cx| {
        let composer = view.composer.read(cx);
        (composer.buffer().text().to_owned(), composer.focus.clone())
    });
    assert_eq!(text, "fix @src/app.rs#5-10 ");
    assert!(cx.update(|window, _| focused.is_focused(window)));
}
