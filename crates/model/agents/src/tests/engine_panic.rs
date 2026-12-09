/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/23 17:00:38.844381
+ Revised: 	2026/12/02 16:35:24.939290
*/

//! An engine that panics: the session says it failed instead of looking stopped on purpose.

use super::*;
use crate::engine::{Engine, EngineParts};
use crate::image_store::{ImageFolder, SessionImages};
use orin_process::ProcessTree;
use std::{
    process::{Command, Stdio},
    sync::{atomic::AtomicBool, mpsc},
    time::Duration,
};

/// The test program itself, listing no tests: a real process that needs no adapter.
pub(super) fn harmless_child() -> std::process::Child {
    let mut command = Command::new(std::env::current_exe().unwrap());
    command
        .args(["--list", "no-such-test"])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    orin_process::configure(&mut command);
    command.spawn().unwrap()
}

#[test]
fn regression_an_engine_that_panics_fails_its_session() {
    let mut child = harmless_child();
    let state: SharedState = Arc::new(Mutex::new(working()));
    let (outbound, _writer) = mpsc::sync_channel(1);
    let (_events, receiver) = mpsc::sync_channel(1);
    let engine = Engine::new(EngineParts {
        tree: Arc::new(ProcessTree::attach_child(&child).unwrap()),
        state: state.clone(),
        shutdown: Arc::new(AtomicBool::new(false)),
        outbound,
        events: receiver,
        cwd: String::new(),
        startup: Duration::from_secs(1),
        images: SessionImages::new(ImageFolder::at(std::env::temp_dir().join("orin-unused"))),
        start: crate::Start::New,
    });
    let panicked = std::thread::spawn(move || {
        let _engine = engine;
        panic!("the engine broke");
    })
    .join();
    assert!(panicked.is_err());
    let state = lock(&state);
    assert_eq!(state.status, AgentStatus::Failed);
    let error = state.error.as_deref().unwrap_or_default();
    assert!(error.contains("Start a new session"), "{error}");
    child.wait().unwrap();
}
