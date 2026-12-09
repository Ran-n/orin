// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/29 00:11:23.464796
//+ Revised: 	2026/11/29 03:04:35.991513
// -----------------------------------------------------------------------------

//! The queue keeps its order, refuses what can't be sent, and stops after a refusal.

use super::*;

fn queue_of(texts: &[&str]) -> PromptQueue {
    let mut queue = PromptQueue::default();
    for text in texts {
        queue.push(Draft::text(*text)).expect("room in the queue");
    }
    queue
}

#[test]
fn unit_push_keeps_order() {
    let mut queue = queue_of(&["first", "second"]);
    assert_eq!(queue.next_to_send(), Some(Draft::text("first")));
    assert_eq!(queue.next_to_send(), Some(Draft::text("second")));
    assert_eq!(queue.next_to_send(), None);
}

#[test]
fn unit_blank_text_is_refused() {
    let mut queue = PromptQueue::default();
    assert_eq!(queue.push(Draft::text(" \n\t")), Err(Refused::Blank));
    assert!(queue.is_empty());
}

#[test]
fn unit_the_21st_message_is_refused() {
    let mut queue = PromptQueue::default();
    for index in 0..MAX_QUEUED {
        queue
            .push(Draft::text(format!("message {index}")))
            .expect("room");
    }
    assert!(queue.is_full());
    assert_eq!(queue.push(Draft::text("one more")), Err(Refused::Full));
    assert_eq!(queue.len(), MAX_QUEUED);
}

#[test]
fn unit_take_returns_the_text_and_removes_it() {
    let mut queue = queue_of(&["a", "b", "c"]);
    assert_eq!(queue.take(1), Some(Draft::text("b")));
    let left: Vec<&str> = queue.messages().map(|draft| draft.text.as_str()).collect();
    assert_eq!(left, ["a", "c"]);
}

#[test]
fn unit_take_out_of_range_takes_nothing() {
    let mut queue = queue_of(&["a"]);
    assert_eq!(queue.take(3), None);
    assert_eq!(queue.len(), 1);
}

#[test]
fn unit_a_refused_message_goes_back_first_and_pauses_until_resumed() {
    let mut queue = queue_of(&["a", "b"]);
    let sent = queue.next_to_send().expect("a message waits");
    queue.refused(sent);
    assert!(queue.is_paused());
    assert_eq!(queue.next_to_send(), None, "paused after a refusal");
    queue.resume();
    assert_eq!(queue.next_to_send(), Some(Draft::text("a")));
}

#[test]
fn unit_a_message_of_images_alone_is_not_blank() {
    let png = orin_agents::ImageAttachment::new("a.png", b"\x89PNG\r\n\x1a\n".to_vec()).unwrap();
    let mut queue = PromptQueue::default();
    let draft = Draft {
        text: String::new(),
        images: vec![png],
        context: None,
    };
    assert_eq!(queue.push(draft), Ok(()));
}
