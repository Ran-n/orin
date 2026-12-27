/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/01 03:18:52.197448
+ Revised: 	2026/12/27 04:04:00.448826
*/

//! The steps of a conversation moving to another engine, taken on each poll: once the new engine
//! has the conversation its session takes the old one's place and the old one stops; if it fails,
//! it is ended and the conversation stays where it was, saying why.
//!
//! Doesn't own: starting the move (`carry.rs`) or the steps themselves
//! (`orin_agents::engine_switch`).

use super::{
    AgentList,
    preferences::Preferences,
    provider_id,
    session_work::{stop_on_own_thread, stop_unlisted},
};
use crate::{agent_view::SwitchTarget, shared::SharedAccess};
use gpui::Context;
use orin_agents::{AgentSession, SwitchStep};
use std::sync::{Arc, Mutex};

impl AgentList {
    /// Take each switch under way one step further.
    pub(super) fn step_switches(&mut self, cx: &mut Context<Self>) {
        for index in 0..self.agents.len() {
            let Some(switch) = self.agents[index].switch.as_mut() else {
                continue;
            };
            match switch.step() {
                SwitchStep::Waiting => {}
                SwitchStep::Ready => self.switch_ready(index, cx),
                SwitchStep::Failed(reason) => self.switch_ended(index, reason, cx),
            }
        }
    }

    /// The new engine has the conversation: its session takes the old one's place, the model is
    /// remembered for the engine, and the old session stops.
    fn switch_ready(&mut self, index: usize, cx: &mut Context<Self>) {
        let Some(target) = self.agents[index].view.read(cx).switching_to().cloned() else {
            // Nothing waits for it any more: it ends like a switch that failed, for the log alone.
            let reason = "The conversation no longer waited for the other engine.".to_owned();
            return self.switch_ended(index, reason, cx);
        };
        let tab = &mut self.agents[index];
        let Some(switch) = tab.switch.take() else {
            return;
        };
        let new = switch.finish(&tab.session);
        let old = std::mem::replace(&mut tab.session, new.clone());
        tab.provider = target.engine;
        tab.preferences = Preferences::for_place(&tab.place);
        tab.pending_options.clear();
        tab.view.update(cx, |view, cx| view.switch_done(new, cx));
        self.remember_switch(&target, cx);
        self.stop_old_engine(old, cx);
        cx.notify();
    }

    /// The model the conversation moved to is the engine's remembered one, and new sessions start
    /// on that engine.
    fn remember_switch(&self, target: &SwitchTarget, cx: &mut Context<Self>) {
        let engine = provider_id(target.engine);
        self.edit_settings(cx, |settings| {
            let remembered = settings.agent_options.entry(engine.to_owned());
            let options = remembered.or_default();
            options.insert(target.option.clone(), target.value.clone());
            settings.selected_provider = engine.into();
        });
    }

    /// The new engine failed: it is ended, and the conversation goes on where it was.
    fn switch_ended(&mut self, index: usize, reason: String, cx: &mut Context<Self>) {
        let tab = &mut self.agents[index];
        if let Some(switch) = tab.switch.take() {
            self.stop_old_engine(switch.session(), cx);
        }
        let view = self.agents[index].view.clone();
        view.update(cx, |view, cx| view.switch_failed(reason, cx));
    }

    /// Stop a session no tab shows any more, on a worker or else a thread of its own.
    fn stop_old_engine(&self, session: Arc<Mutex<AgentSession>>, cx: &mut Context<Self>) {
        let kept = session.clone();
        if !self.try_submit(move || stop_unlisted(&session, None), cx) {
            stop_on_own_thread(kept, None);
        }
    }
}
