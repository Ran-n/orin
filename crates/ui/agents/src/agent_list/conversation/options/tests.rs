/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/23 17:32:03.469796
+ Revised: 	2026/12/02 16:35:27.619593
*/

//! When a session's options can change.

use super::changes::Changes;
use crate::agent_view::SwitchTarget;
use orin_agents::{AgentSnapshot, AgentStatus, ConfigOption, Provider};

fn of(status: AgentStatus) -> Changes {
    let mut snapshot = AgentSnapshot::new(Provider::Claude);
    snapshot.status = status;
    Changes::of(&snapshot, None)
}

fn option(category: &str) -> ConfigOption {
    ConfigOption {
        id: category.into(),
        name: category.into(),
        category: Some(category.into()),
        current: String::new(),
        choices: Vec::new(),
        legacy_model: false,
    }
}

#[test]
fn regression_options_change_only_while_the_agent_takes_them() {
    // The pickers of a starting or ended session could be pressed, and were then refused.
    assert_eq!(of(AgentStatus::Ready), Changes::Open);
    for waiting in [AgentStatus::Starting, AgentStatus::AuthRequired] {
        assert_eq!(of(waiting), Changes::Waiting, "{waiting:?}");
    }
    for busy in [
        AgentStatus::Working,
        AgentStatus::WaitingPermission,
        AgentStatus::Cancelling,
    ] {
        assert_eq!(of(busy), Changes::Busy, "{busy:?}");
    }
    assert_eq!(of(AgentStatus::Failed), Changes::Over);
    assert_eq!(of(AgentStatus::Stopped), Changes::Over);
}

#[test]
fn unit_while_a_turn_runs_only_the_model_chip_opens() {
    let busy = of(AgentStatus::WaitingPermission);
    assert!(
        busy.opens(&option("model")),
        "its menu says why the models wait"
    );
    assert!(!busy.opens(&option("mode")));
    assert!(!of(AgentStatus::Starting).opens(&option("model")));
}

#[test]
fn unit_no_chip_opens_while_the_conversation_moves() {
    let mut snapshot = AgentSnapshot::new(Provider::Claude);
    snapshot.status = AgentStatus::Ready;
    let target = SwitchTarget {
        engine: Provider::Codex,
        option: "model".into(),
        value: "gpt".into(),
        model_name: "GPT".into(),
    };
    let changes = Changes::of(&snapshot, Some(&target));
    assert_eq!(changes, Changes::Switching);
    assert!(!changes.opens(&option("model")));
}
