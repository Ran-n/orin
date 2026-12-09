/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/01 01:20:05.259716
+ Revised: 	2026/12/02 16:35:27.845977
*/

//! The models of every engine, for Orin's model picker: kept in the model cache whenever a session
//! or a probe reads them, and grouped by engine for the session whose chip opened the picker.
//!
//! Doesn't own: the cache's file (`orin_agents::model_cache`), when engines are probed
//! (`probing.rs`), or the menu drawn from the groups (the workspace's option menu).

use super::{
    AgentList,
    carry::WAIT_FOR_AGENT,
    engines::{EngineState, Unavailable},
};
use crate::shared::SharedAccess;
use gpui::{App, Context};
use orin_agents::{ConfigOption, ModelCache, ProbeSessions, Provider};
use std::{collections::BTreeMap, path::PathBuf};

/// The status under a ready engine's name while its models are read, and when they couldn't be.
pub const READING_MODELS: &str = "Reading models…";
pub const MODELS_UNREAD: &str = "Couldn't read models";
pub(super) const TARGET: &str = "orin::agents";

/// Each engine's models as last read, the file they are kept in, and the probes that read them.
#[derive(Default)]
pub(super) struct ModelBook {
    pub(super) cache: ModelCache,
    pub(super) path: Option<PathBuf>,
    /// The sessions probes run, which quitting ends.
    pub(super) probes: ProbeSessions,
    /// The engines probed this run, and why a probe failed.
    pub(super) probed: Vec<Provider>,
    pub(super) errors: BTreeMap<Provider, String>,
    /// The launch's probes have begun; sign-ins found later start theirs.
    pub(super) warming: bool,
}

/// What choosing one of an engine's models does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ModelChoice {
    /// The session runs on this engine: the model changes in place.
    InSession,
    /// The session hasn't begun: it starts again on this engine with the model.
    Restart,
    /// The conversation moves to this engine with the model, given what was said so far.
    CarryOver,
    /// It can't be chosen, for the reason given.
    Blocked(String),
}

/// One engine's group in the model picker, headed by the engine's name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EngineModels {
    pub provider: Provider,
    /// Why the heading is greyed and lists nothing; `None` when its models are listed.
    pub unavailable: Option<Unavailable>,
    pub models: Option<ConfigOption>,
    pub choice: ModelChoice,
}

impl AgentList {
    /// Keep the models in `cache`, saved from now on to `path`.
    pub fn use_model_cache(&mut self, path: PathBuf, cache: ModelCache) {
        self.models.path = Some(path);
        self.models.cache = cache;
    }

    /// The models `provider` offered when last read.
    pub fn cached_models(&self, provider: Provider) -> Option<&ConfigOption> {
        self.models.cache.models(provider)
    }

    /// Each engine's group for the picker of the session at `index`, in `Provider::ALL` order.
    pub fn engine_models(&self, index: usize, cx: &App) -> Vec<EngineModels> {
        let Some(tab) = self.agents.get(index) else {
            return Vec::new();
        };
        let snapshot = &tab.view.read(cx).snapshot;
        let other = if !snapshot.has_spoken() {
            ModelChoice::Restart
        } else if snapshot.is_busy() {
            ModelChoice::Blocked(WAIT_FOR_AGENT.to_owned())
        } else {
            ModelChoice::CarryOver
        };
        Provider::ALL
            .into_iter()
            .map(|provider| match provider == tab.provider {
                true => EngineModels {
                    provider,
                    unavailable: None,
                    models: snapshot.model_option().cloned(),
                    choice: ModelChoice::InSession,
                },
                false => self.other_engine(provider, other.clone()),
            })
            .collect()
    }

    /// An engine the session doesn't run on, listed from the cache.
    fn other_engine(&self, provider: Provider, choice: ModelChoice) -> EngineModels {
        let unavailable = match self.engine_state(provider) {
            EngineState::Unavailable(reason) => Some(reason),
            EngineState::Ready => self.unread_models(provider),
        };
        EngineModels {
            provider,
            models: self
                .cached_models(provider)
                .filter(|_| unavailable.is_none())
                .cloned(),
            unavailable,
            choice,
        }
    }

    /// Why a ready engine's models aren't known yet; `None` once they are.
    fn unread_models(&self, provider: Provider) -> Option<Unavailable> {
        if self.cached_models(provider).is_some() {
            return None;
        }
        let name = provider.models_name();
        Some(match self.models.errors.get(&provider) {
            Some(error) => Unavailable {
                status: MODELS_UNREAD,
                reason: format!("Orin couldn't read {name}'s models: {error}"),
            },
            None => Unavailable {
                status: READING_MODELS,
                reason: format!("Orin is reading {name}'s models"),
            },
        })
    }

    /// Keep each session's models in the cache, saving it when they changed.
    pub(super) fn note_session_models(&mut self, cx: &mut Context<Self>) {
        let mut changed = false;
        for tab in &self.agents {
            if let Some(models) = tab.view.read(cx).snapshot.model_option() {
                changed |= self.models.cache.record(tab.provider, models);
            }
        }
        if changed {
            self.save_model_cache(cx);
        }
    }

    /// A probe's answer: the engine's models, kept, or why they couldn't be read.
    pub fn models_probed(
        &mut self,
        provider: Provider,
        result: anyhow::Result<ConfigOption>,
        cx: &mut Context<Self>,
    ) {
        match result {
            Ok(models) => {
                self.models.errors.remove(&provider);
                if self.models.cache.record(provider, &models) {
                    self.save_model_cache(cx);
                }
            }
            Err(error) => {
                self.models.errors.insert(provider, error.to_string());
            }
        }
        cx.notify();
    }

    fn save_model_cache(&self, cx: &mut Context<Self>) {
        let Some(path) = self.models.path.clone() else {
            return;
        };
        let cache = self.models.cache.clone();
        self.run_off_the_ui_thread(
            "orin-model-cache",
            move || {
                if let Err(error) = cache.save(&path) {
                    tracing::error!(target: TARGET, error = format!("{error:#}"), "model cache could not be saved");
                }
            },
            cx,
        );
    }
}

#[cfg(all(test, feature = "test-support"))]
pub(super) mod tests;
