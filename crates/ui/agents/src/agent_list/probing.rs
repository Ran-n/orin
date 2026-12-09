/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/01 01:20:05.283592
+ Revised: 	2026/12/02 16:35:28.210129
*/

//! Looking at engines' models at launch: once the sign-ins are known, each signed-in engine the
//! model cache doesn't know yet is probed, all at once and off the UI thread, once per run.
//!
//! Doesn't own: the probe itself (`orin_agents::model_probe`) or what is kept of its answer
//! (`models.rs`).

use super::{AgentList, engines::EngineState, models::TARGET};
use crate::{events::Event, shared::SharedAccess};
use gpui::Context;
use orin_agents::{
    AgentSession, ProbeCommand, Provider,
    accounts::SignIn,
    model_probe::{self, PROBE_LIMIT},
};
use orin_process::own_thread::run_on_own_thread;
use std::sync::{Arc, Mutex};

impl AgentList {
    /// At launch: check the sign-ins, then look at the models of each signed-in engine the cache
    /// doesn't know, once per run. Later sign-ins are looked at as they are found.
    pub fn warm_models(&mut self, cx: &mut Context<Self>) {
        self.models.warming = true;
        self.check_accounts_once(cx);
        self.probe_unknown_models(cx);
    }

    /// Start a probe for each engine that needs one, all at once on a thread of their own.
    pub(super) fn probe_unknown_models(&mut self, cx: &mut Context<Self>) {
        if !self.models.warming || self.closing(cx) {
            return;
        }
        let engines: Vec<Provider> = Provider::ALL
            .into_iter()
            .filter(|provider| self.needs_probe(*provider))
            .collect();
        if engines.is_empty() {
            return;
        }
        self.models.probed.extend(&engines);
        let commands = engines
            .into_iter()
            .map(|provider| (provider, self.probe_command(provider, cx)))
            .collect();
        let (sessions, sender) = (self.models.probes.clone(), self.sender.clone());
        run_on_own_thread("orin-model-probes", move || {
            for (provider, result) in model_probe::probe_all(commands, &sessions, PROBE_LIMIT) {
                if sender.send(Event::Models { provider, result }).is_err() {
                    tracing::debug!(target: TARGET, "window closed during a model probe");
                }
            }
        });
    }

    /// Ready, signed in, not known to the cache, and not looked at yet this run.
    pub(super) fn needs_probe(&self, provider: Provider) -> bool {
        let signed_in = self.stands_in(provider)
            || self
                .account(provider)
                .is_some_and(|account| matches!(account.sign_in, SignIn::SignedIn(_)));
        signed_in
            && !self.models.probed.contains(&provider)
            && self.cached_models(provider).is_none()
            && self.engine_state(provider) == EngineState::Ready
    }

    /// How a probe starts `provider`: as a session would, with Settings › Agents › Launch. The
    /// test fixture's stand-in keeps its own environment.
    fn probe_command(&self, provider: Provider, cx: &gpui::App) -> ProbeCommand {
        match self
            .test_agent
            .as_deref()
            .filter(|_| self.stands_in(provider))
        {
            Some(program) => ProbeCommand::Program(provider.stand_in(program)),
            None => ProbeCommand::Adapter(self.launch_settings(provider, cx)),
        }
    }

    /// How many probes are running.
    pub fn running_probes(&self) -> usize {
        self.models.probes.running()
    }

    /// Every session, the probes' included, for quitting to end; no probe starts after this.
    pub fn sessions_for_quitting(&self) -> Vec<Arc<Mutex<AgentSession>>> {
        let mut sessions = self.sessions();
        sessions.extend(self.models.probes.close());
        sessions
    }
}
