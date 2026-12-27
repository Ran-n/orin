/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/11 17:35:23.247522
+ Revised: 	2026/12/27 03:43:36.161450
*/

//! The engine: one thread that owns a session's protocol, sends what the user asks for, and turns
//! what the adapter answers into changes of the shared state.
//!
//! Doesn't own: the adapter process and its pipes (`session.rs`, `transport.rs`).

use std::{
    collections::BTreeMap,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc::{Receiver, RecvTimeoutError, SyncSender},
    },
    time::{Duration, Instant},
};

use anyhow::{Context, Result, bail, ensure};
use serde_json::Value;
mod cleanup;
mod controls;
mod inbound;
mod responses;
mod waiting;

use super::{
    AgentStatus, OptionTicket, Start, Words,
    image_store::SessionImages,
    protocol,
    state::{SharedState, lock},
    texts::adapter,
    words::sentence,
};
use orin_process::ProcessTree;

/// How long an adapter may take to wind down a cancelled turn before the session is failed.
/// Adapters stop their tools first, so this is generous; a hung adapter is still caught.
const CANCEL_GRACE: Duration = Duration::from_secs(15);
/// An agent's own sign-in can wait for the user in a browser.
const AUTHENTICATE_TIMEOUT: Duration = Duration::from_secs(120);
/// Opening a session after initialize or sign-in.
const NEW_SESSION_TIMEOUT: Duration = Duration::from_secs(30);

pub(super) enum Control {
    Prompt(crate::Prompt),
    /// The conversation another engine held, as context: neither it nor the reply is shown.
    Handoff(String),
    Cancel,
    Permission(String, Option<String>),
    Authenticate(String),
    SetConfig(OptionChange),
}
/// Set a session option (by id) to one of its offered values; `ticket` names the change.
#[derive(Clone)]
pub(super) struct OptionChange {
    pub(super) ticket: OptionTicket,
    pub(super) option_id: String,
    pub(super) value: String,
}
pub(super) enum Event {
    Frame(Value),
    Control(Control),
    TransportError(String),
    Eof,
    /// The adapter process exited with this code (`None`: ended by a signal).
    Exited(Option<i32>),
    /// The session is stopping.
    Stop,
}
#[derive(Clone)]
enum Request {
    Initialize,
    NewSession,
    /// An earlier session, opened again with its conversation replayed.
    LoadSession,
    /// An earlier session, gone on with without its conversation.
    ResumeSession,
    Prompt,
    /// A prompt whose turn is kept out of the conversation.
    Handoff,
    Authenticate,
    SetConfig(OptionChange),
}

pub(super) struct Engine {
    tree: Arc<ProcessTree>,
    state: SharedState,
    shutdown: Arc<AtomicBool>,
    outbound: SyncSender<Value>,
    events: Receiver<Event>,
    cwd: String,
    pending: BTreeMap<u64, Request>,
    next_id: u64,
    deadline: Option<Instant>,
    cleaned: bool,
    /// The error shown for a refused option change, cleared when a later change succeeds.
    option_error: Option<String>,
    /// Where the images the user sends are moved once sent.
    images: SessionImages,
    /// How the next session opens: new, or an earlier one again; new once that one is open.
    start: Start,
}

/// What an engine is built from: the adapter's process tree and the channels around it. The
/// adapter process itself belongs to the thread waiting on it, which sends `Event::Exited`.
pub(crate) struct EngineParts {
    pub tree: Arc<ProcessTree>,
    pub state: SharedState,
    pub shutdown: Arc<AtomicBool>,
    pub outbound: SyncSender<Value>,
    pub events: Receiver<Event>,
    pub cwd: String,
    /// How long the adapter may take to answer `initialize` (longer when npx downloads it).
    pub startup: Duration,
    /// Where the images the user sends are moved once sent.
    pub images: SessionImages,
    /// A new session, or an earlier one opened again.
    pub start: Start,
}

impl Engine {
    pub(super) fn new(parts: EngineParts) -> Self {
        Self {
            tree: parts.tree,
            state: parts.state,
            shutdown: parts.shutdown,
            outbound: parts.outbound,
            events: parts.events,
            cwd: parts.cwd,
            pending: BTreeMap::new(),
            next_id: 2,
            deadline: Some(Instant::now() + parts.startup),
            cleaned: false,
            option_error: None,
            images: parts.images,
            start: parts.start,
        }
    }

    pub(super) fn run(mut self) {
        self.pending.insert(1, Request::Initialize);
        if let Err(error) = self
            .send(protocol::initialize())
            .and_then(|()| self.event_loop())
        {
            // Error text is UI data and may contain agent/user text; never log it.
            tracing::error!("ACP session failed");
            lock(&self.state).fail(sentence(&error));
        }
        self.cleanup();
    }

    fn allocate(&mut self, request: Request) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        self.pending.insert(id, request);
        id
    }
    fn send(&self, frame: Value) -> Result<()> {
        self.outbound
            .try_send(frame)
            .map_err(|_| Words::new(adapter::not_accepting).into())
    }
}
