/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/01 01:20:05.306111
+ Revised: 	2026/12/02 16:35:28.334682
*/

//! Choosing another engine's model before the first message: a session on that engine starts with
//! the model, then takes the old session's place and its unsent text, and the old one stops.
//! Nothing is lost, since nothing was said; until the new one is ready the old one stays.
//!
//! Doesn't own: starting a session (`sessions.rs`), sending the model once it is ready
//! (`options.rs`, `preferences.rs`), or another engine's model once the conversation has begun
//! (`carry.rs`).

use super::{
    AgentList, AgentListEvent, AgentTab, OptionChoice,
    launch::Kind,
    preferences::{Preferences, Remembered},
    replacement::{Replacement, Replaces},
};
use crate::shared::SharedAccess;
use gpui::{Context, EntityId};
use orin_agents::Provider;

const IMAGES_ATTACHED: &str =
    "Send or remove the attached images before choosing another engine's model.";

/// A model of another engine than the session's: the engine, and the choice of its model option.
#[derive(Clone, Copy, Debug)]
pub struct EngineModel<'a> {
    pub engine: Provider,
    pub choice: OptionChoice<'a>,
}

impl AgentList {
    /// Choose `model`, of another engine than the session at `index` runs on: before the first
    /// message the session starts again there, after it the conversation moves there.
    pub fn switch_engine(&mut self, index: usize, model: EngineModel, cx: &mut Context<Self>) {
        let spoken = self.agents.get(index).map(|tab| {
            let view = tab.view.read(cx);
            view.snapshot.has_spoken()
        });
        match spoken {
            Some(true) => self.carry_over(index, model, cx),
            Some(false) => self.restart_on(index, model, cx),
            None => {}
        }
    }

    /// Start the session at `index` again on `model`'s engine, with that model.
    fn restart_on(&mut self, index: usize, model: EngineModel, cx: &mut Context<Self>) {
        let EngineModel {
            engine: provider,
            choice,
        } = model;
        let Some((view, place)) = self
            .agents
            .get(index)
            .map(|tab| (tab.view.entity_id(), tab.place.clone()))
        else {
            return;
        };
        if let Some(refusal) = self.restart_refusal(index, provider, cx) {
            self.fail(refusal, cx);
            return;
        }
        let model = Remembered {
            option: choice.option.to_owned(),
            value: choice.value.to_owned(),
        };
        tracing::info!(target: "orin::agents", engine = provider.label(), "session restarts on another engine");
        if self.start(provider, place.clone(), cx) {
            self.replacement = Some(Replacement {
                view,
                provider,
                place,
                model,
                how: Replaces::Restart,
            });
        }
    }

    /// Why the session at `index` can't start again on `provider` now; `None` when it can.
    fn restart_refusal(
        &self,
        index: usize,
        provider: Provider,
        cx: &Context<Self>,
    ) -> Option<String> {
        let tab = &self.agents[index];
        if tab.view.read(cx).movable_draft(cx).is_none() {
            Some(IMAGES_ATTACHED.to_owned())
        } else {
            self.start_block(provider, Kind::from(&tab.place), cx)
        }
    }

    /// Where `tab`, just started on `provider`, goes: in the place of the session it replaces,
    /// whose unsent text it takes, or `None` to be added after the others.
    pub(super) fn replaced_slot(
        &mut self,
        provider: Provider,
        tab: &mut AgentTab,
        cx: &mut Context<Self>,
    ) -> Option<usize> {
        let replacement = self
            .replacement
            .take_if(|waiting| waiting.takes(provider, &tab.place))?;
        tab.preferences = Preferences::for_place(&tab.place).wanting(replacement.model);
        let index = self.replaceable(replacement.view, cx)?;
        let old = &self.agents[index];
        let draft = old.view.read(cx).movable_draft(cx).unwrap_or_default();
        if !self.stop_in_background(old.session.clone(), cx) {
            return None;
        }
        let old = self.agents.remove(index);
        cx.emit(AgentListEvent::Closed(old.view.entity_id()));
        tab.view
            .update(cx, |view, cx| view.restore_draft(draft, cx));
        Some(index)
    }

    /// The place of the session shown as `view`, while it can still be replaced: nothing said,
    /// and no images waiting to be sent.
    fn replaceable(&self, view: EntityId, cx: &Context<Self>) -> Option<usize> {
        let index = self
            .agents
            .iter()
            .position(|tab| tab.view.entity_id() == view)?;
        let old = self.agents[index].view.read(cx);
        (!old.snapshot.has_spoken() && old.movable_draft(cx).is_some()).then_some(index)
    }

    /// The replacement failed to start, for `reason`: the old session stays as it was, and a
    /// conversation that was to move says why; `reason` is given back when nothing said it.
    pub(super) fn forget_replacement(
        &mut self,
        reason: String,
        cx: &mut Context<Self>,
    ) -> Option<String> {
        match self.replacement.take() {
            Some(waiting) if waiting.how == Replaces::CarryOver => {
                self.carry_failed(waiting.view, reason, cx);
                None
            }
            _ => Some(reason),
        }
    }
}

#[cfg(all(test, feature = "test-support"))]
mod tests;
