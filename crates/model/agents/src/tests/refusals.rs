/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/25 13:56:47.912946
+ Revised: 	2026/12/02 16:35:24.995876
*/

//! What an agent may not do: ids too long to keep, and permission requests that can't be shown. A
//! refusal says why and leaves nothing behind.

use super::engine_panic::harmless_child;
use super::*;
use crate::{
    engine::{Control, Engine, EngineParts, Event},
    image_store::{ImageFolder, SessionImages},
};
use orin_process::ProcessTree;
use std::{
    sync::{atomic::AtomicBool, mpsc},
    time::Duration,
};

/// How many messages either queue of a played session holds.
const QUEUE: usize = 8;

/// The session `state` is in once an engine has handled `frames`.
fn play(state: AgentSnapshot, frames: Vec<Value>) -> AgentSnapshot {
    play_events(state, frames.into_iter().map(Event::Frame).collect())
}

/// The session `state` is in once an engine has handled `queued`, all waiting before it starts.
fn play_events(state: AgentSnapshot, queued: Vec<Event>) -> AgentSnapshot {
    let mut child = harmless_child();
    let state: SharedState = Arc::new(Mutex::new(state));
    let (outbound, _written) = mpsc::sync_channel(QUEUE);
    let (events, receiver) = mpsc::sync_channel(QUEUE);
    let folder = tempfile::tempdir().unwrap();
    let engine = Engine::new(EngineParts {
        tree: Arc::new(ProcessTree::attach_child(&child).unwrap()),
        state: state.clone(),
        shutdown: Arc::new(AtomicBool::new(false)),
        outbound,
        events: receiver,
        cwd: String::new(),
        startup: Duration::from_secs(60),
        images: SessionImages::new(ImageFolder::at(folder.path().join("images"))),
        start: crate::Start::New,
    });
    for event in queued {
        events.try_send(event).unwrap();
    }
    events.try_send(Event::Stop).unwrap();
    engine.run();
    child.wait().unwrap();
    let state = lock(&state);
    state.clone()
}

fn permission_frame(params: Value) -> Value {
    json!({"jsonrpc":"2.0","id":"p","method":"session/request_permission","params":params})
}

#[test]
fn regression_a_session_with_an_overlong_id_is_refused() {
    // It was kept whole, up to a message's 16 MiB, and sent back with every message.
    let played = play(
        AgentSnapshot::new(Provider::Claude),
        vec![
            json!({"jsonrpc":"2.0","id":1,"result":{"protocolVersion":1}}),
            json!({"jsonrpc":"2.0","id":2,"result":{"sessionId":"s".repeat(5_000)}}),
        ],
    );
    assert_eq!(played.session_id, None);
    assert_eq!(played.status, AgentStatus::Failed);
    let error = played.error.unwrap();
    assert!(error.contains("start a new session"), "{error}");
}

#[test]
fn regression_a_permission_request_with_an_overlong_id_is_refused() {
    // Its id was kept whole, up to a message's 16 MiB, for each of 32 waiting requests.
    let mut state = working();
    let refused = permissions::receive(&mut state, &json!("x".repeat(5_000)), &permission("a"));
    assert!(refused.is_err());
    assert!(state.pending_permissions.is_empty());
}

#[test]
fn unit_both_ways_past_the_message_size_limit_name_it() {
    let size = format!("{} MiB", protocol::MAX_FRAME_BYTES >> 20);
    let decoded = protocol::decode(&vec![b' '; protocol::MAX_FRAME_BYTES + 1]).unwrap_err();
    assert!(decoded.to_string().contains(&size), "{decoded}");
    let read = transport::OutputError::TooLong.to_string();
    assert!(read.contains(&size), "{read}");
}

#[test]
fn unit_an_invalid_request_is_still_blamed_on_the_adapter() {
    let mut request = permission("allow");
    request["options"] = json!([]);
    let played = play(working(), vec![permission_frame(request)]);
    let error = played.error.unwrap();
    assert!(error.contains("invalid permission request"), "{error}");
}

#[test]
fn regression_a_request_with_bad_options_leaves_no_call_behind() {
    // The call was recorded before the options were checked, so one that never ran was shown.
    let mut state = working();
    let mut request = permission("allow");
    request["options"] = json!([]);
    assert!(permissions::receive(&mut state, &json!(1), &request).is_err());
    assert!(state.tool_calls.is_empty());
}

#[test]
fn regression_two_answers_queued_for_one_request_say_nothing_of_the_second() {
    // The second found the request gone and the session showed "no longer pending".
    let request = serde_json::to_string(&json!("p")).unwrap();
    let answer = || Event::Control(Control::Permission(request.clone(), Some("allow".into())));
    let frame = Event::Frame(permission_frame(permission("allow")));
    let played = play_events(working(), vec![frame, answer(), answer()]);
    assert_eq!(played.error, None);
    assert!(played.pending_permissions.is_empty());
}
