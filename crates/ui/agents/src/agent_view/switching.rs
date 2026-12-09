/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/01 03:18:52.085379
+ Revised: 	2026/12/02 16:35:29.353649
*/

//! The conversation on its way to another engine, as its view shows it: "Switching to …" while the
//! new engine gets ready (messages written meanwhile wait in the queue), the new session in the
//! old one's place once it is, or the reason it failed with Retry.
//!
//! Doesn't own: running the switch (`agent_list/carry.rs`, `orin_agents::engine_switch`).

#[cfg(all(test, feature = "test-support"))]
mod tests;

use super::{AgentAction, AgentView};
use gpui::Context;
use orin_agents::{AgentSession, Provider};
use std::sync::{Arc, Mutex};

/// The model a conversation moves to: its engine, the option and value that choose it, and its
/// name as the picker shows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SwitchTarget {
    pub engine: Provider,
    pub option: String,
    pub value: String,
    pub model_name: String,
}

impl SwitchTarget {
    /// "GPT-5 · ChatGPT": the model and the name its engine's models go by.
    pub fn label(&self) -> String {
        format!("{} · {}", self.model_name, self.engine.models_name())
    }
}

/// Where the conversation is in moving to another engine.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Switch {
    #[default]
    Idle,
    /// The new engine is getting ready.
    Running(SwitchTarget),
    /// It failed, for the reason given; Retry tries the same model again.
    Failed {
        target: SwitchTarget,
        reason: String,
    },
}

impl AgentView {
    /// The model the conversation is moving to, while it is.
    pub fn switching_to(&self) -> Option<&SwitchTarget> {
        match &self.switch {
            Switch::Running(target) => Some(target),
            _ => None,
        }
    }

    /// The new engine is getting ready for `target`; what is written meanwhile waits.
    pub fn begin_switch(&mut self, target: SwitchTarget, cx: &mut Context<Self>) {
        self.switch = Switch::Running(target);
        self.sync_placeholder(cx);
        cx.notify();
    }

    /// The switch failed: the old session goes on, and the reason shows with Retry.
    pub fn switch_failed(&mut self, reason: String, cx: &mut Context<Self>) {
        let Switch::Running(target) = self.switch.clone() else {
            tracing::warn!(target: "orin::agents", %reason, "a switch nothing waited for ended");
            return;
        };
        tracing::warn!(target: "orin::agents", engine = target.engine.label(), %reason, "conversation stayed on its engine");
        self.switch = Switch::Failed { target, reason };
        self.sync_placeholder(cx);
        self.send_queued(cx);
        cx.notify();
    }

    /// The new engine has the conversation: it takes the old session's place from now on, and
    /// what waited in the queue goes to it.
    pub fn switch_done(&mut self, session: Arc<Mutex<AgentSession>>, cx: &mut Context<Self>) {
        self.switch = Switch::Idle;
        self.session = session;
        let snapshot = self
            .session
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
            .snapshot();
        self.take_snapshot(snapshot);
        self.sync_placeholder(cx);
        self.send_queued(cx);
        cx.notify();
    }

    /// Retry: ask the list to move the conversation to the model that failed.
    pub fn retry_switch(&mut self, cx: &mut Context<Self>) {
        if let Switch::Failed { target, .. } = std::mem::take(&mut self.switch) {
            cx.emit(AgentAction::RetrySwitch(target));
        }
        cx.notify();
    }

    /// The reason the last switch failed, while it is shown.
    pub fn switch_failure(&self) -> Option<&str> {
        match &self.switch {
            Switch::Failed { reason, .. } => Some(reason),
            _ => None,
        }
    }

    /// Forget a failure once the conversation has moved on.
    pub(super) fn forget_switch_failure(&mut self) {
        if matches!(self.switch, Switch::Failed { .. }) {
            self.switch = Switch::Idle;
        }
    }
}
