/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/10 00:31:43.379091
+ Revised: 	2026/12/10 00:31:43.379091
*/

//! Steps of a switch that don't need an engine: the model it moves to, a choice still unanswered,
//! a model the engine refuses, and a switch that runs out of time.

use super::{EngineSwitch, ModelPick, Stage, SwitchStep};
use crate::{AgentSnapshot, OptionOutcome, OptionTicket, Provider, tests::idle_session};
use std::{
    process::Child,
    time::{Duration, Instant},
};

fn pick() -> ModelPick {
    ModelPick {
        option: "model".into(),
        value: "gpt-5".into(),
    }
}

/// A switch whose new session is idle, with the child that ends along with it.
fn switch() -> (EngineSwitch, Child) {
    let (session, child) = idle_session();
    let switch = EngineSwitch::new(session, pick(), AgentSnapshot::new(Provider::Claude));
    (switch, child)
}

/// Drop the switch, which ends its session, and wait until the session's child is gone.
fn end(switch: EngineSwitch, mut child: Child) {
    drop(switch);
    child.wait().unwrap();
}

#[test]
fn unit_a_switch_moves_to_the_model_it_was_given() {
    let (switch, child) = switch();
    assert_eq!(switch.model(), &pick());
    end(switch, child);
}

#[test]
fn unit_a_model_choice_still_unanswered_keeps_the_switch_waiting() {
    let (mut switch, child) = switch();
    switch.stage = Stage::Choosing(OptionTicket(7));
    assert_eq!(switch.step(), SwitchStep::Waiting);
    assert_eq!(switch.stage, Stage::Choosing(OptionTicket(7)));
    end(switch, child);
}

#[test]
fn unit_a_model_the_engine_refuses_fails_the_switch_with_its_reason() {
    let (mut switch, child) = switch();
    {
        let session = switch.session();
        let session = session.lock().unwrap();
        let mut state = crate::state::lock(&session.state);
        state.error = Some("unknown model".into());
        state.record_option(OptionTicket(7), OptionOutcome::Refused);
    }
    switch.stage = Stage::Choosing(OptionTicket(7));
    assert_eq!(
        switch.step(),
        SwitchStep::Failed("Claude Code didn't take the model: unknown model".into())
    );
    end(switch, child);
}

#[test]
fn unit_a_switch_past_its_time_limit_fails_saying_so() {
    let (mut switch, child) = switch();
    switch.deadline = Instant::now() - Duration::from_secs(1);
    assert_eq!(
        switch.step(),
        SwitchStep::Failed("The other engine wasn't ready within 300 s.".into())
    );
    end(switch, child);
}
