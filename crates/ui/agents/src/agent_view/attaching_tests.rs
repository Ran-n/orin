/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/29 03:04:35.462060
+ Revised: 	2026/12/02 16:35:29.012637
*/

//! Images in the message box as a component: pasted, dropped or picked images join the draft
//! when the agent reads images and they fit, and say why when they don't; they travel with a
//! queued message and come back with Edit.

use super::{
    AgentView,
    component_tests::{conversation, show, snapshot},
};
use gpui::{ClipboardItem, Entity, Image, ImageFormat, TestAppContext, VisualTestContext};
use orin_agents::{AgentSnapshot, AgentStatus, ImageAttachment, attachments::MAX_IMAGES};

const PNG: &[u8] = b"\x89PNG\r\n\x1a\nimage";

fn reading_images(status: AgentStatus) -> AgentSnapshot {
    let mut state = snapshot(status);
    state.prompt_images = true;
    state
}

fn png(name: &str) -> ImageAttachment {
    ImageAttachment::new(name, PNG.to_vec()).expect("an image")
}

fn attached(view: &Entity<AgentView>, cx: &mut VisualTestContext) -> Vec<String> {
    view.read_with(cx, |view, _| {
        view.attached
            .iter()
            .map(|image| image.name.clone())
            .collect()
    })
}

fn error(view: &Entity<AgentView>, cx: &mut VisualTestContext) -> Option<String> {
    view.read_with(cx, |view, _| view.error.clone())
}

/// Paste a PNG into the focused message box with Ctrl+V.
fn paste_png(view: &Entity<AgentView>, cx: &mut VisualTestContext) {
    let focus = view.read_with(cx, |view, cx| view.composer.read(cx).focus.clone());
    cx.update(|window, _| window.focus(&focus));
    let image = Image::from_bytes(ImageFormat::Png, PNG.to_vec());
    cx.update(|_, cx| cx.write_to_clipboard(ClipboardItem::new_image(&image)));
    cx.simulate_keystrokes("ctrl-v");
    cx.run_until_parked();
}

#[gpui::test]
fn component_a_pasted_screenshot_joins_the_draft(cx: &mut TestAppContext) {
    let (view, cx) = conversation(cx);
    show(&view, reading_images(AgentStatus::Ready), cx);
    paste_png(&view, cx);
    paste_png(&view, cx);
    assert_eq!(
        attached(&view, cx),
        ["Pasted image 1.png", "Pasted image 2.png"]
    );
    view.read_with(cx, |view, cx| {
        assert!(view.has_draft(cx), "images alone are a draft");
        let controls = view.controls.borrow();
        assert!(controls["agent-send"].enabled, "images alone can be sent");
        assert!(
            controls.contains_key("attached-remove-0") && controls.contains_key("agent-attach")
        );
    });
    assert_eq!(
        view.read_with(cx, |view, cx| view
            .composer
            .read(cx)
            .buffer()
            .text()
            .to_owned()),
        "",
        "nothing was typed"
    );
}

#[gpui::test]
fn component_an_agent_that_reads_no_images_says_so(cx: &mut TestAppContext) {
    let (view, cx) = conversation(cx);
    show(&view, snapshot(AgentStatus::Ready), cx);
    paste_png(&view, cx);
    assert!(attached(&view, cx).is_empty());
    assert_eq!(
        error(&view, cx).as_deref(),
        Some("Claude Code doesn't take images.")
    );
    view.read_with(cx, |view, _| {
        assert!(
            !view.controls.borrow().contains_key("agent-attach"),
            "no paperclip"
        );
    });
}

#[gpui::test]
fn component_dropped_files_are_checked_by_their_bytes(cx: &mut TestAppContext) {
    let folder = tempfile::tempdir().expect("a scratch folder");
    let shot = folder.path().join("shot.png");
    let notes = folder.path().join("notes.png");
    std::fs::write(&shot, PNG).expect("written");
    std::fs::write(&notes, "only text").expect("written");
    let (view, cx) = conversation(cx);
    show(&view, reading_images(AgentStatus::Ready), cx);
    view.update(cx, |view, cx| view.attach_paths(vec![shot, notes], cx));
    cx.run_until_parked();
    assert_eq!(attached(&view, cx), ["shot.png"]);
    assert_eq!(
        error(&view, cx).as_deref(),
        Some("Only PNG, JPEG, GIF and WebP images can be attached.")
    );
}

#[gpui::test]
fn component_the_21st_image_is_refused(cx: &mut TestAppContext) {
    let (view, cx) = conversation(cx);
    show(&view, reading_images(AgentStatus::Ready), cx);
    view.update(cx, |view, cx| {
        for index in 0..=MAX_IMAGES {
            view.attach(Ok(png(&format!("{index}.png"))), cx);
        }
    });
    assert_eq!(attached(&view, cx).len(), MAX_IMAGES);
    assert_eq!(
        error(&view, cx).as_deref(),
        Some("A message can hold 20 images.")
    );
}

#[gpui::test]
fn component_an_image_can_be_taken_out_of_the_draft(cx: &mut TestAppContext) {
    let (view, cx) = conversation(cx);
    show(&view, reading_images(AgentStatus::Ready), cx);
    view.update(cx, |view, cx| {
        view.attach(Ok(png("a.png")), cx);
        view.attach(Ok(png("b.png")), cx);
        view.remove_attached(0, cx);
    });
    assert_eq!(attached(&view, cx), ["b.png"]);
}

#[gpui::test]
fn component_images_travel_with_a_queued_message_and_come_back_with_edit(cx: &mut TestAppContext) {
    let (view, cx) = conversation(cx);
    show(&view, reading_images(AgentStatus::Working), cx);
    view.update(cx, |view, cx| {
        view.attach(Ok(png("a.png")), cx);
        view.send_prompt(cx);
    });
    cx.run_until_parked();
    view.read_with(cx, |view, _| {
        assert!(view.attached.is_empty(), "the box is cleared");
        let queued: Vec<_> = view.queue.messages().collect();
        assert_eq!(queued.len(), 1);
        assert_eq!(queued[0].images.len(), 1);
    });
    view.update(cx, |view, cx| view.edit_queued(0, cx));
    assert_eq!(attached(&view, cx), ["a.png"]);
}

#[test]
fn regression_a_kept_picture_holds_its_bytes_so_their_address_is_never_reused() {
    let pictures = super::pictures::Pictures::default();
    let image = png("a.png");
    pictures.of(&image);
    assert_eq!(
        std::sync::Arc::strong_count(&image.data),
        2,
        "the cache holds the bytes while it keeps their picture"
    );
    pictures.keep_only(std::iter::empty());
    assert_eq!(
        std::sync::Arc::strong_count(&image.data),
        1,
        "a forgotten picture lets its bytes go"
    );
}
