// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/26 10:09:43.773870
//+ Revised: 	2026/11/26 10:09:43.773870
// -----------------------------------------------------------------------------

//! Stopping a session whose processes outlive its first stop.

use crate::{AgentSession, Provider};
use orin_process::ProcessTree;
use std::{
    process::{Command, Stdio},
    sync::{Arc, mpsc},
    time::{Duration, Instant},
};

/// A process that runs for a minute unless it is ended.
fn long_child() -> std::process::Child {
    #[cfg(windows)]
    let mut command = {
        let mut command = Command::new("ping");
        command.args(["-n", "60", "127.0.0.1"]);
        command
    };
    #[cfg(unix)]
    let mut command = {
        let mut command = Command::new("sleep");
        command.arg("60");
        command
    };
    command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    orin_process::configure(&mut command);
    command.spawn().unwrap()
}

#[test]
fn regression_a_session_whose_threads_never_started_still_ends_its_processes() {
    // Stopping skipped a session with no threads, so an adapter whose first thread couldn't start
    // (or whose first terminate failed) was never ended.
    let mut child = long_child();
    let tree = Arc::new(ProcessTree::attach_child(&child).unwrap());
    let (events, _receiver) = mpsc::sync_channel(1);
    drop(AgentSession::unstarted(
        Provider::Claude,
        events,
        tree.clone(),
        child.id(),
    ));
    let deadline = Instant::now() + Duration::from_secs(10);
    let ended = loop {
        if child.try_wait().unwrap().is_some() {
            break true;
        }
        if Instant::now() > deadline {
            break false;
        }
        std::thread::sleep(Duration::from_millis(20));
    };
    if !ended {
        tree.terminate().unwrap();
        child.wait().unwrap();
    }
    assert!(ended, "the adapter outlived its session");
}
