// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/23 17:32:03.469796
//+ Revised: 	2026/11/23 17:32:03.469796
// -----------------------------------------------------------------------------

//! When a session's options can change.

use super::Changes;
use orin_agents::{AgentSnapshot, AgentStatus, Provider};

#[test]
fn regression_options_change_only_while_the_agent_takes_them() {
    // The pickers of a starting or ended session could be pressed, and were then refused.
    let of = |status| {
        let mut snapshot = AgentSnapshot::new(Provider::Claude);
        snapshot.status = status;
        Changes::of(&snapshot)
    };
    assert_eq!(of(AgentStatus::Ready), Changes::Open);
    for waiting in [
        AgentStatus::Starting,
        AgentStatus::AuthRequired,
        AgentStatus::Working,
        AgentStatus::WaitingPermission,
        AgentStatus::Cancelling,
    ] {
        assert_eq!(of(waiting), Changes::Waiting, "{waiting:?}");
    }
    assert_eq!(of(AgentStatus::Failed), Changes::Over);
    assert_eq!(of(AgentStatus::Stopped), Changes::Over);
}
