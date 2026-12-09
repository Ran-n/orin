/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/01 01:09:57.189502
+ Revised: 	2026/12/02 16:35:24.318804
*/

//! A quiet look at an engine's models: its adapter is started in a throwaway folder, asked to open
//! a session, and ended as soon as the session lists its models. Orin's model picker can then
//! list an engine no session runs on yet (`model_cache.rs` keeps the answer).
//!
//! Doesn't own: which engines are looked at, or when (the agent list decides at launch).

mod sessions;

pub use sessions::ProbeSessions;

use crate::{AgentSession, AgentSnapshot, AgentStatus, ConfigOption, Provider};
use anyhow::{Context, Result, bail};
use std::{
    path::Path,
    process::Command,
    sync::{Arc, Mutex},
    thread,
    time::{Duration, Instant},
};
use tempfile::TempDir;

/// The longest a probe may take, start to end.
pub const PROBE_LIMIT: Duration = Duration::from_secs(60);
/// How often a probe looks at what its session has said.
const POLL: Duration = Duration::from_millis(25);
const TARGET: &str = "orin::agents";

/// How a probe starts its engine.
pub enum ProbeCommand {
    /// The engine's adapter, found and started as a session would start it.
    Adapter(crate::Launch),
    /// A program that speaks ACP in its place, such as the test fixture.
    Program(Command),
}

/// One engine's probe: its session and the folder the session works in.
pub struct ModelProbe {
    provider: Provider,
    session: Arc<Mutex<AgentSession>>,
    folder: TempDir,
    sessions: ProbeSessions,
}

impl ModelProbe {
    /// Start `provider` in a new folder of the system's temporary folder. Refused once `sessions`
    /// was closed by quitting.
    pub fn start(
        provider: Provider,
        command: ProbeCommand,
        sessions: &ProbeSessions,
    ) -> Result<Self> {
        let folder = tempfile::Builder::new()
            .prefix("orin-model-probe-")
            .tempdir()
            .context("The folder for a look at the models could not be made.")?;
        let session = match command {
            ProbeCommand::Adapter(launch) => {
                AgentSession::reopen_in_path(provider, folder.path(), &launch, crate::Start::New)
            }
            ProbeCommand::Program(program) => {
                AgentSession::spawn_command(provider, program, folder.path())
            }
        }?;
        let session = sessions.adopt(session)?;
        tracing::debug!(target: TARGET, provider = provider.label(), "model probe started");
        Ok(Self {
            provider,
            session,
            folder,
            sessions: sessions.clone(),
        })
    }

    /// The folder the probe's adapter works in, deleted when the probe ends.
    pub fn folder(&self) -> &Path {
        self.folder.path()
    }

    /// The adapter's own process, for the fixture tests that check it ends.
    #[cfg(feature = "agent-fixture")]
    pub fn process_id(&self) -> u32 {
        self.session
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
            .process_id()
    }

    /// The models the engine lists, waited for until `limit` has passed since now; then the
    /// adapter is ended and its folder deleted, whatever came of it.
    pub fn finish(self, limit: Duration) -> Result<ConfigOption> {
        let models = self.wait(Instant::now() + limit, limit);
        self.end();
        models
    }

    fn wait(&self, deadline: Instant, limit: Duration) -> Result<ConfigOption> {
        loop {
            let snapshot = self.snapshot();
            if let Some(models) = listed(&snapshot)? {
                return Ok(models);
            }
            if Instant::now() >= deadline {
                bail!(
                    "{} didn't list its models within {} s.",
                    self.provider.label(),
                    limit.as_secs()
                );
            }
            thread::sleep(POLL);
        }
    }

    fn snapshot(&self) -> AgentSnapshot {
        let session = self.session.lock();
        session
            .unwrap_or_else(|poison| poison.into_inner())
            .snapshot()
    }

    /// End the adapter, then delete its folder; a failure of either is logged.
    fn end(self) {
        let stopped = self
            .session
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
            .stop();
        if let Err(error) = stopped {
            tracing::error!(target: TARGET, provider = self.provider.label(), %error, "model probe's adapter could not be ended");
        }
        self.sessions.release(&self.session);
        if let Err(error) = self.folder.close() {
            tracing::error!(target: TARGET, provider = self.provider.label(), %error, "model probe's folder could not be deleted");
        }
    }
}

/// The models the session lists; `None` while it is still starting; an error once it can't list
/// them any more.
fn listed(snapshot: &AgentSnapshot) -> Result<Option<ConfigOption>> {
    if let Some(models) = snapshot.model_option() {
        return Ok(Some(models.clone()));
    }
    let label = snapshot.provider.label();
    match snapshot.status {
        AgentStatus::Starting => Ok(None),
        AgentStatus::AuthRequired => bail!("{label} isn't signed in."),
        AgentStatus::Failed => bail!(
            "{label} ended before it listed its models: {}",
            snapshot.error.as_deref().unwrap_or("no reason given")
        ),
        AgentStatus::Stopped => bail!("The look at {label}'s models was stopped."),
        _ => bail!("{label} offers no choice of model."),
    }
}

/// Look at each engine's models at once, every look bounded by `limit`; each failure is logged.
pub fn probe_all(
    engines: Vec<(Provider, ProbeCommand)>,
    sessions: &ProbeSessions,
    limit: Duration,
) -> Vec<(Provider, Result<ConfigOption>)> {
    thread::scope(|scope| {
        let probes: Vec<_> = engines
            .into_iter()
            .map(|(provider, command)| {
                let probe = scope.spawn(move || probe_one(provider, command, sessions, limit));
                (provider, probe)
            })
            .collect();
        probes
            .into_iter()
            .map(|(provider, probe)| (provider, joined(provider, probe.join())))
            .collect()
    })
}

fn probe_one(
    provider: Provider,
    command: ProbeCommand,
    sessions: &ProbeSessions,
    limit: Duration,
) -> Result<ConfigOption> {
    let models =
        ModelProbe::start(provider, command, sessions).and_then(|probe| probe.finish(limit));
    match &models {
        Ok(models) => {
            tracing::info!(target: TARGET, provider = provider.label(), models = models.choices.len(), "engine's models read");
        }
        Err(error) if sessions.is_closed() => {
            tracing::info!(target: TARGET, provider = provider.label(), %error, "model probe ended by quitting");
        }
        Err(error) => {
            tracing::error!(target: TARGET, provider = provider.label(), %error, "model probe failed");
        }
    }
    models
}

fn joined(
    provider: Provider,
    joined: thread::Result<Result<ConfigOption>>,
) -> Result<ConfigOption> {
    joined.unwrap_or_else(|_| {
        tracing::error!(target: TARGET, provider = provider.label(), "model probe panicked");
        bail!(
            "The look at {}'s models stopped unexpectedly.",
            provider.label()
        )
    })
}

#[cfg(test)]
mod tests;
