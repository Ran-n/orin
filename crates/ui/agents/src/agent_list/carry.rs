/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/01 03:18:52.152581
+ Revised: 	2026/12/02 16:35:27.381455
*/

//! Choosing another engine's model once the conversation has begun: a session starts on that
//! engine in the same folder, is given the model and the conversation so far, and then takes the
//! old session's place in the same tab, row, review list and queue; the old one stops. Until then
//! the old one goes on, and if the new one fails it is ended and the conversation says why, with
//! Retry.
//!
//! Doesn't own: taking the switch's steps (`switch_steps.rs`, `orin_agents::engine_switch`), what
//! the conversation shows of it (`agent_view/switching.rs`), or a switch before the first message
//! (`restart.rs`).

#[cfg(all(test, feature = "test-support"))]
mod tests;

use super::{
    AgentList, EngineModel, launch::Kind, preferences::Remembered, replacement::Replacement,
};
use crate::{agent_view::SwitchTarget, shared::SharedAccess, shell_data::Workplace};
use gpui::{Context, EntityId};
use orin_agents::{AgentSession, EngineSwitch, ModelPick, Provider};

/// Why another engine's model can't be chosen while a turn runs or a permission waits.
pub const WAIT_FOR_AGENT: &str = "Wait until the agent finishes";
/// Why it can't be chosen while the conversation already moves.
pub const SWITCH_UNDER_WAY: &str = "Wait until the switch to the other model finishes";

impl AgentList {
    /// Move the conversation at `index` to `model`'s engine, with that model.
    pub(super) fn carry_over(&mut self, index: usize, model: EngineModel, cx: &mut Context<Self>) {
        let Some((view, place)) = self
            .agents
            .get(index)
            .map(|tab| (tab.view.clone(), tab.place.clone()))
        else {
            return;
        };
        if let Some(refusal) = self.carry_refusal(index, model.engine, cx) {
            self.fail(refusal, cx);
            return;
        }
        let target = self.target(model);
        if !self.start(target.engine, place.clone(), cx) {
            return;
        }
        tracing::info!(target: "orin::agents", engine = target.engine.label(), "conversation moves to another engine");
        self.replacement = Some(Replacement::carrying(view.entity_id(), &target, place));
        view.update(cx, |view, cx| view.begin_switch(target, cx));
    }

    /// Why the conversation at `index` can't move to `engine` now; `None` when it can.
    fn carry_refusal(&self, index: usize, engine: Provider, cx: &Context<Self>) -> Option<String> {
        let tab = &self.agents[index];
        let view = tab.view.read(cx);
        if view.switching_to().is_some() {
            Some(SWITCH_UNDER_WAY.to_owned())
        } else if !view.snapshot.takes_options() {
            Some(WAIT_FOR_AGENT.to_owned())
        } else {
            self.start_block(engine, Kind::from(&tab.place), cx)
        }
    }

    /// What `model` names, with the model's name from the engine's cached list.
    fn target(&self, model: EngineModel) -> SwitchTarget {
        let EngineModel { engine, choice } = model;
        let listed = self.cached_models(engine).and_then(|models| {
            let found = models
                .choices
                .iter()
                .find(|item| item.value == choice.value);
            found.map(|item| item.name.clone())
        });
        SwitchTarget {
            engine,
            option: choice.option.to_owned(),
            value: choice.value.to_owned(),
            model_name: listed.unwrap_or_else(|| choice.value.to_owned()),
        }
    }

    /// The session just started on `provider` in `place`, when a conversation waits to move to
    /// it: the switch begins in that conversation's tab. Any other session is given back.
    pub(super) fn carry_into(
        &mut self,
        (provider, place): (Provider, &Workplace),
        session: AgentSession,
        cx: &mut Context<Self>,
    ) -> Option<AgentSession> {
        let Some(replacement) = self
            .replacement
            .take_if(|replacement| replacement.carries_to((provider, place)))
        else {
            return Some(session);
        };
        let view = replacement.view();
        let Some(tab) = self
            .agents
            .iter_mut()
            .find(|tab| tab.view.entity_id() == view)
        else {
            // The conversation was closed while the engine started; a chat's folder went with it.
            self.stop_stale((place.clone(), session), cx);
            return None;
        };
        let conversation = tab.view.read(cx).snapshot.clone();
        tab.switch = Some(EngineSwitch::new(
            session,
            replacement.model_pick(),
            conversation,
        ));
        None
    }

    /// A start for a waiting conversation failed: it stays on its engine and says why.
    pub(super) fn carry_failed(&mut self, view: EntityId, reason: String, cx: &mut Context<Self>) {
        if let Some(tab) = self.agents.iter().find(|tab| tab.view.entity_id() == view) {
            tab.view
                .update(cx, |view, cx| view.switch_failed(reason, cx));
        }
    }

    /// Retry moving the conversation shown as `view` to `target`.
    pub(super) fn retry_switch(
        &mut self,
        view: EntityId,
        target: &SwitchTarget,
        cx: &mut Context<Self>,
    ) {
        let Some(index) = self
            .agents
            .iter()
            .position(|tab| tab.view.entity_id() == view)
        else {
            return;
        };
        let choice = super::OptionChoice {
            option: &target.option,
            value: &target.value,
        };
        let model = EngineModel {
            engine: target.engine,
            choice,
        };
        self.carry_over(index, model, cx);
    }
}

impl Replacement {
    /// The model the waiting conversation moves to.
    fn model_pick(&self) -> ModelPick {
        let Remembered { option, value } = self.model().clone();
        ModelPick { option, value }
    }
}
