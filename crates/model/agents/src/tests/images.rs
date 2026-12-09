/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/30 23:10:24.662838
+ Revised: 	2026/12/02 16:35:24.968615
*/

//! A conversation takes any number of images: there is no limit per conversation, and the bytes
//! of the images it has sent wait in files, not in memory.

use super::engine_panic::harmless_child;
use super::*;
use crate::{
    ImageAttachment, Prompt,
    attachments::MAX_IMAGE_BYTES,
    engine::{Control, Engine, EngineParts, Event},
    image_store::{ImageFolder, SessionImages},
};
use orin_process::ProcessTree;
use std::{
    path::Path,
    sync::{atomic::AtomicBool, mpsc},
    time::Duration,
};

/// Messages of five 5 MB images each, 150 MB in all: half again the old 100 MB limit.
const MESSAGES: usize = 6;
const IMAGES_PER_MESSAGE: usize = 5;

/// One 5 MB PNG; its clones share its bytes.
fn large_png() -> ImageAttachment {
    let mut bytes = b"\x89PNG\r\n\x1a\n".to_vec();
    bytes.resize(MAX_IMAGE_BYTES, 7);
    ImageAttachment::new("large.png", bytes).unwrap()
}

fn total_sent(state: &AgentSnapshot) -> usize {
    state
        .messages
        .iter()
        .flat_map(|message| &message.attachments)
        .map(|image| image.size)
        .sum()
}

#[test]
fn regression_a_conversation_takes_150_mb_of_images() {
    // It refused new images once it held 100 MiB of them ("Conversation reached its 100 MiB
    // image limit").
    let image = large_png();
    let mut state = working();
    for _ in 0..MESSAGES {
        state.user_message("look", vec![image.clone(); IMAGES_PER_MESSAGE]);
    }
    assert_eq!(
        total_sent(&state),
        MESSAGES * IMAGES_PER_MESSAGE * MAX_IMAGE_BYTES
    );
    assert!(total_sent(&state) > 100 * 1_024 * 1_024);
}

/// The answer that ends the turn of the prompt with request id `id`.
fn turn_ended(id: u64) -> Event {
    Event::Frame(json!({"jsonrpc":"2.0","id":id,"result":{"stopReason":"end_turn"}}))
}

/// The session once an engine has sent `prompts` one turn after another, its images moved into
/// `folder`. What it writes to the adapter is read and let go as it comes.
fn send_all(prompts: Vec<Prompt>, folder: &Path) -> AgentSnapshot {
    let mut child = harmless_child();
    let state: SharedState = Arc::new(Mutex::new(working()));
    let (outbound, written) = mpsc::sync_channel(prompts.len() + 2);
    let (events, receiver) = mpsc::sync_channel(prompts.len() * 2 + 1);
    let engine = Engine::new(EngineParts {
        tree: Arc::new(ProcessTree::attach_child(&child).unwrap()),
        state: state.clone(),
        shutdown: Arc::new(AtomicBool::new(false)),
        outbound,
        events: receiver,
        cwd: String::new(),
        startup: Duration::from_secs(60),
        images: SessionImages::new(ImageFolder::at(folder.to_path_buf())),
        start: crate::Start::New,
    });
    let reader = std::thread::spawn(move || written.into_iter().count());
    // Request 1 is `initialize`; each prompt takes the next id.
    for (id, prompt) in (2..).zip(prompts) {
        events
            .try_send(Event::Control(Control::Prompt(prompt)))
            .unwrap();
        events.try_send(turn_ended(id)).unwrap();
    }
    events.try_send(Event::Stop).unwrap();
    engine.run();
    reader.join().unwrap();
    child.wait().unwrap();
    lock(&state).clone()
}

#[test]
fn integration_150_mb_of_sent_images_wait_in_files_not_in_memory() {
    let folder = tempfile::tempdir().unwrap();
    let image = large_png();
    let prompts = (0..MESSAGES)
        .map(|_| Prompt {
            images: vec![image.clone(); IMAGES_PER_MESSAGE],
            ..Prompt::text("look")
        })
        .collect();
    let state = send_all(prompts, folder.path());
    assert_eq!(state.error, None);
    assert_eq!(
        total_sent(&state),
        MESSAGES * IMAGES_PER_MESSAGE * MAX_IMAGE_BYTES
    );
    let sent: Vec<_> = state
        .messages
        .iter()
        .flat_map(|message| &message.attachments)
        .collect();
    assert_eq!(sent.len(), MESSAGES * IMAGES_PER_MESSAGE);
    for image in sent {
        assert!(
            image.data.is_empty(),
            "the conversation holds no image bytes"
        );
        let stored = image.stored.as_deref().expect("a file for each image");
        assert_eq!(
            std::fs::metadata(stored).unwrap().len(),
            MAX_IMAGE_BYTES as u64
        );
    }
    // Nothing but this test holds the bytes any more: the prompts let them go once sent.
    assert_eq!(Arc::strong_count(&image.data), 1);
}

#[test]
fn regression_an_image_that_cant_be_written_stays_in_memory_and_is_still_sent() {
    let folder = tempfile::tempdir().unwrap();
    // A file where the session's folder should be: the folder can't be made.
    let blocked = folder.path().join("images");
    std::fs::write(&blocked, b"not a folder").unwrap();
    let image = ImageAttachment::new("small.png", b"\x89PNG\r\n\x1a\nimage".to_vec()).unwrap();
    let prompt = Prompt {
        images: vec![image.clone()],
        ..Prompt::text("look")
    };
    let state = send_all(vec![prompt], &blocked);
    assert_eq!(state.error, None, "nothing is refused");
    let kept = &state.messages[0].attachments[0];
    assert_eq!(kept.stored, None);
    assert_eq!(&*kept.data, &*image.data, "the bytes stay with the message");
}
