/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/10 11:03:07.956758
+ Revised: 	2026/12/10 11:03:07.956758
*/

//! Images sent with a prompt: they reach the agent as image blocks, wait in a file instead of
//! memory while the session is open, and are refused by an agent that doesn't read them.

use super::support::{ready, spawn, wait};
use orin_agents::{AgentMessage, AgentStatus, ImageAttachment, MessageRole, Prompt};

const PNG: &[u8] = b"\x89PNG\r\n\x1a\nimage";
const JPEG: &[u8] = &[0xFF, 0xD8, 0xFF, 0xE0, 1, 2];

#[test]
fn integration_images_reach_the_agent_as_image_blocks() {
    let directory = tempfile::tempdir().unwrap();
    let mut session = spawn("normal", directory.path());
    let state = ready(&session);
    assert!(state.prompt_images, "the fixture says it reads images");
    let images = vec![
        ImageAttachment::new("shot.png", PNG.to_vec()).unwrap(),
        ImageAttachment::new("photo.jpg", JPEG.to_vec()).unwrap(),
    ];
    session
        .send(Prompt {
            images,
            ..Prompt::text("What is this?")
        })
        .unwrap();
    let state = wait(&session, |state| {
        state.status == AgentStatus::Ready && state.messages.len() == 2
    });
    assert_eq!(
        state.messages[1].text,
        "Saw 2 images: image/png, image/jpeg."
    );
    let sent = &state.messages[0];
    assert_eq!(sent.role, MessageRole::User);
    let names: Vec<_> = sent
        .attachments
        .iter()
        .map(|image| image.name.as_str())
        .collect();
    assert_eq!(names, ["shot.png", "photo.jpg"]);
    let folder = stored_folder(sent, &[PNG, JPEG]);
    session.stop().unwrap();
    assert!(
        !folder.exists(),
        "a stopped session leaves no images behind"
    );
}

/// The folder `message`'s images wait in, once each is checked to hold `bytes` there and none
/// of them in memory.
fn stored_folder(message: &AgentMessage, bytes: &[&[u8]]) -> std::path::PathBuf {
    for (image, expected) in message.attachments.iter().zip(bytes) {
        assert!(image.data.is_empty(), "a sent image's bytes leave memory");
        let file = image
            .stored
            .as_deref()
            .expect("a sent image waits in a file");
        assert_eq!(std::fs::read(file).unwrap(), *expected);
    }
    let first = message.attachments[0].stored.as_deref().unwrap();
    first.parent().unwrap().to_path_buf()
}

#[test]
fn integration_an_agent_without_image_support_refuses_images() {
    let directory = tempfile::tempdir().unwrap();
    let mut session = spawn("no-images", directory.path());
    let state = ready(&session);
    assert!(!state.prompt_images);
    let image = ImageAttachment::new("shot.png", PNG.to_vec()).unwrap();
    let error = session
        .send(Prompt {
            images: vec![image],
            ..Prompt::text("What is this?")
        })
        .unwrap_err();
    assert_eq!(error.to_string(), "Claude Code doesn't take images.");
    assert!(session.snapshot().messages.is_empty(), "nothing was sent");
    session.stop().unwrap();
}
