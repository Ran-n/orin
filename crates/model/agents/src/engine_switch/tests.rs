/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/01 03:18:51.994283
+ Revised: 	2026/12/02 16:35:23.759207
*/

//! What a step reads in the new session's state: when it has ended, and how its handoff ended.

use super::{Stage, ended, handed_off};
use crate::{AgentSnapshot, AgentStatus, Provider};

fn snapshot(status: AgentStatus, error: Option<&str>) -> AgentSnapshot {
    let mut snapshot = AgentSnapshot::new(Provider::Codex);
    snapshot.status = status;
    snapshot.error = error.map(str::to_owned);
    snapshot
}

#[test]
fn unit_a_session_that_ended_says_why() {
    let failed = ended(&snapshot(AgentStatus::Failed, Some("no adapter"))).unwrap();
    assert_eq!(failed.to_string(), "Codex could not start: no adapter");
    let signed_out = ended(&snapshot(AgentStatus::AuthRequired, None)).unwrap();
    assert!(
        signed_out.to_string().contains("isn't signed in"),
        "{signed_out}"
    );
    let stopped = ended(&snapshot(AgentStatus::Stopped, None)).unwrap();
    assert!(stopped.to_string().contains("stopped"), "{stopped}");
}

#[test]
fn unit_a_session_still_going_has_not_ended() {
    for status in [
        AgentStatus::Starting,
        AgentStatus::Ready,
        AgentStatus::Working,
        AgentStatus::WaitingPermission,
        AgentStatus::Cancelling,
    ] {
        assert!(ended(&snapshot(status, None)).is_none(), "{status:?}");
    }
}

#[test]
fn unit_a_handoff_ends_ready_or_with_the_engines_refusal() {
    let ready = handed_off(&snapshot(AgentStatus::Ready, None)).unwrap();
    assert_eq!(ready, Stage::Ready);
    let refused = handed_off(&snapshot(AgentStatus::Ready, Some("too long"))).unwrap_err();
    assert_eq!(
        refused.to_string(),
        "Codex couldn't take the conversation: too long"
    );
}
