/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/30 23:10:24.713259
+ Revised: 	2026/12/02 16:35:29.165949
*/

//! Sent images are drawn from their files and kept decoded only while on screen; a file gone
//! shows as unavailable and is said once in the log. A draft's images are still drawn from memory.

use super::{
    AgentView,
    component_tests::{conversation, show, snapshot},
    pictures::Pictures,
};
use gpui::{Entity, ImageSource, TestAppContext, VisualTestContext};
use orin_agents::{AgentMessage, AgentSnapshot, AgentStatus, ImageAttachment, MessageRole};
use std::{collections::HashSet, path::Path, sync::Arc};

const PNG: &[u8] = b"\x89PNG\r\n\x1a\nimage";

fn png() -> ImageAttachment {
    ImageAttachment::new("shot.png", PNG.to_vec()).expect("an image")
}

/// An image sent with a message, its bytes moved to `file`.
fn sent(file: &Path) -> ImageAttachment {
    let mut image = png();
    image.spill(file).expect("written");
    image
}

/// A conversation of one message, which carries `image`.
fn with_image(image: ImageAttachment) -> AgentSnapshot {
    let mut state = snapshot(AgentStatus::Ready);
    let mut message = AgentMessage::new(MessageRole::User, "look");
    message.attachments = vec![image];
    state.messages.push(Arc::new(message));
    state
}

/// Draw the conversation again, as the next frame does.
fn redraw(view: &Entity<AgentView>, cx: &mut VisualTestContext) {
    view.update(cx, |_, cx| cx.notify());
    cx.run_until_parked();
}

fn held(view: &Entity<AgentView>, cx: &mut VisualTestContext) -> HashSet<std::path::PathBuf> {
    view.read_with(cx, |view, _| view.pictures.held())
}

#[test]
fn unit_a_sent_image_is_drawn_from_its_file_and_a_draft_from_its_bytes() {
    let folder = tempfile::tempdir().expect("a scratch folder");
    let file = folder.path().join("1.png");
    let pictures = Pictures::default();
    assert!(matches!(
        pictures.of(&sent(&file)),
        ImageSource::Resource(_)
    ));
    assert!(matches!(pictures.of(&png()), ImageSource::Image(_)));
    assert_eq!(pictures.held(), HashSet::from([file]));
}

#[gpui::test]
fn component_a_sent_image_is_let_go_once_no_longer_drawn(cx: &mut TestAppContext) {
    let folder = tempfile::tempdir().expect("a scratch folder");
    let file = folder.path().join("1.png");
    let (view, cx) = conversation(cx);
    show(&view, with_image(sent(&file)), cx);
    assert_eq!(
        held(&view, cx),
        HashSet::from([file]),
        "drawn from its file"
    );
    show(&view, snapshot(AgentStatus::Ready), cx);
    redraw(&view, cx);
    assert!(held(&view, cx).is_empty(), "off screen, it is let go");
}

#[gpui::test]
fn component_a_sent_image_whose_file_is_gone_shows_as_unavailable(cx: &mut TestAppContext) {
    let folder = tempfile::tempdir().expect("a scratch folder");
    let file = folder.path().join("1.png");
    let image = sent(&file);
    std::fs::remove_file(&file).expect("deleted");
    let (view, cx) = conversation(cx);
    show(&view, with_image(image), cx);
    redraw(&view, cx);
    redraw(&view, cx);
    let missing = view.read_with(cx, |view, _| view.pictures.missing());
    assert_eq!(missing, HashSet::from([file]));
}
