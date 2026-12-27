/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/01 01:09:57.213400
+ Revised: 	2026/12/27 03:43:36.759390
*/

//! The sessions probes are running, so quitting can end them: once closed, no probe starts again.

use crate::{AgentSession, Words, texts::engines as texts};
use anyhow::{Result, bail};
use std::sync::{Arc, Mutex, MutexGuard};

#[derive(Default)]
struct Registry {
    closed: bool,
    sessions: Vec<Arc<Mutex<AgentSession>>>,
}

/// Shared by every probe and by whoever ends them; clones share the same sessions.
#[derive(Clone, Default)]
pub struct ProbeSessions(Arc<Mutex<Registry>>);

impl ProbeSessions {
    /// Every running probe's session, for quitting to end; no probe starts after this.
    pub fn close(&self) -> Vec<Arc<Mutex<AgentSession>>> {
        let mut registry = self.lock();
        registry.closed = true;
        std::mem::take(&mut registry.sessions)
    }

    pub fn is_closed(&self) -> bool {
        self.lock().closed
    }

    /// How many probes are running.
    pub fn running(&self) -> usize {
        self.lock().sessions.len()
    }

    /// Hold `session` until its probe ends; once closed, it is stopped at once and refused.
    pub(super) fn adopt(&self, session: AgentSession) -> Result<Arc<Mutex<AgentSession>>> {
        let session = Arc::new(Mutex::new(session));
        let mut registry = self.lock();
        if registry.closed {
            drop(registry);
            stop(&session);
            bail!(Words::new(texts::look_while_quitting));
        }
        registry.sessions.push(session.clone());
        Ok(session)
    }

    /// The probe of `session` has ended.
    pub(super) fn release(&self, session: &Arc<Mutex<AgentSession>>) {
        self.lock()
            .sessions
            .retain(|held| !Arc::ptr_eq(held, session));
    }

    fn lock(&self) -> MutexGuard<'_, Registry> {
        self.0.lock().unwrap_or_else(|poison| poison.into_inner())
    }
}

fn stop(session: &Mutex<AgentSession>) {
    let mut session = session.lock().unwrap_or_else(|poison| poison.into_inner());
    if let Err(error) = session.stop() {
        tracing::error!(target: "orin::agents", %error, "a model probe started while quitting could not be ended");
    }
}
