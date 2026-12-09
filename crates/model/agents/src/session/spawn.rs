/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/11 17:52:05.350474
+ Revised: 	2026/12/02 16:35:24.820421
*/

//! Starting a session: the adapter process, the pipes to it, and one thread for each thing that
//! waits on it.
//!
//! Doesn't own: which command starts an agent (`provider.rs`) or what is said to it (`engine.rs`).

use super::{
    process::{launch, watch_exit},
    *,
};
use crate::Launch;
use serde_json::Value;

use super::{
    pipes::Pipes,
    working_dir::{protocol_cwd, working_directory},
};
use crate::{Start, permissions::MAX_PENDING_PERMISSIONS, provider::AdapterSource};
use std::{process::Child, time::Duration};

/// How long an adapter may take to answer its first messages.
const STARTUP: Duration = Duration::from_secs(30);
const DOWNLOAD_STARTUP: Duration = Duration::from_secs(300);
/// Frames waiting to be written to the adapter: a cancel answers every pending permission at once
/// and then says so, with room for what was already waiting.
const OUTBOUND_QUEUE: usize = MAX_PENDING_PERMISSIONS + 16;

/// The first start through npx downloads the adapter, which can take minutes.
fn startup_limit(source: AdapterSource) -> Duration {
    match source {
        AdapterSource::Installed => STARTUP,
        AdapterSource::Download => DOWNLOAD_STARTUP,
    }
}

impl AgentSession {
    /// Start the agent found on `path` on a background thread. Initialization progress appears in
    /// the snapshot.
    pub fn spawn_in_path(
        provider: Provider,
        cwd: &Path,
        path: Option<&std::ffi::OsStr>,
    ) -> Result<Self> {
        Self::reopen_in_path(provider, cwd, &Launch::on_path(path), Start::New)
    }

    /// Start the agent found on `launch`'s path, with its variables and wrapper, opening the
    /// session `start` names: a new one, or an earlier one again.
    pub fn reopen_in_path(
        provider: Provider,
        cwd: &Path,
        launch: &Launch,
        start: Start,
    ) -> Result<Self> {
        let (command, source) = provider.command_in(launch)?;
        Self::spawn_with(provider, command, (cwd, start), startup_limit(source))
    }

    /// Use a custom ACP command, also useful for entirely offline protocol fixtures.
    pub fn spawn_command(provider: Provider, command: Command, cwd: &Path) -> Result<Self> {
        Self::reopen_command(provider, command, cwd, Start::New)
    }

    /// A custom ACP command opening the session `start` names.
    pub fn reopen_command(
        provider: Provider,
        command: Command,
        cwd: &Path,
        start: Start,
    ) -> Result<Self> {
        Self::spawn_with(provider, command, (cwd, start), STARTUP)
    }

    fn spawn_with(
        provider: Provider,
        mut command: Command,
        (cwd, start): (&Path, Start),
        startup: Duration,
    ) -> Result<Self> {
        let cwd = working_directory(cwd)?;
        let cwd_text = protocol_cwd(&cwd)?;
        let (mut child, tree) = launch(&mut command, &cwd)?;
        let pipes = Pipes::take(&mut child)?;
        let (events, receiver) = mpsc::sync_channel(QUEUE_CAPACITY);
        let (outbound, writer) = mpsc::sync_channel(OUTBOUND_QUEUE);
        let mut session = Self::unstarted(provider, events, tree.clone(), child.id());
        let engine = Engine::new(EngineParts {
            tree,
            state: session.state.clone(),
            shutdown: session.shutdown.clone(),
            outbound,
            events: receiver,
            cwd: cwd_text,
            startup,
            images: SessionImages::new(session.own_images()),
            start,
        });
        // The exit watcher, the transport threads, then the engine, in that order.
        session.watch_exit(child)?;
        session.start_transport(pipes, writer)?;
        session.start("orin-acp-session", move || engine.run())?;
        tracing::info!(provider = provider.label(), "ACP adapter launched");
        Ok(session)
    }

    /// A session with its shared state and no threads yet.
    pub(crate) fn unstarted(
        provider: Provider,
        events: SyncSender<Event>,
        tree: Arc<ProcessTree>,
        process_id: u32,
    ) -> Self {
        Self {
            events,
            state: Arc::new(Mutex::new(AgentSnapshot::new(provider))),
            shutdown: Arc::new(AtomicBool::new(false)),
            tree,
            workers: Vec::new(),
            ended: false,
            process_id,
            next_option: AtomicU64::new(1),
            images: vec![ImageFolder::for_new_session()],
        }
    }

    /// The folder this session's own sent images go to.
    fn own_images(&self) -> ImageFolder {
        self.images
            .first()
            .cloned()
            .unwrap_or_else(ImageFolder::for_new_session)
    }

    /// A thread that reports when the adapter process exits.
    fn watch_exit(&mut self, child: Child) -> Result<()> {
        let (exit_events, exit_shutdown) = (self.events.clone(), self.shutdown.clone());
        let exit_tree = self.tree.clone();
        self.start("orin-acp-wait", move || {
            watch_exit(child, exit_tree, exit_events, exit_shutdown)
        })
    }

    /// One thread each for the adapter's output, its input, and its diagnostics.
    fn start_transport(&mut self, pipes: Pipes, writer: mpsc::Receiver<Value>) -> Result<()> {
        let Pipes {
            stdin,
            stdout,
            stderr,
        } = pipes;
        let (events, shutdown) = (self.events.clone(), self.shutdown.clone());
        self.start("orin-acp-output", move || {
            transport::read_stdout(stdout, events, shutdown)
        })?;
        let (events, shutdown) = (self.events.clone(), self.shutdown.clone());
        self.start("orin-acp-input", move || {
            transport::write_stdin(stdin, writer, events, shutdown)
        })?;
        let shutdown = self.shutdown.clone();
        self.start("orin-acp-diagnostics", move || {
            transport::drain_stderr(stderr, shutdown)
        })
    }

    fn start(&mut self, name: &str, task: impl FnOnce() + Send + 'static) -> Result<()> {
        self.workers
            .push(thread::Builder::new().name(name.into()).spawn(task)?);
        Ok(())
    }
}
