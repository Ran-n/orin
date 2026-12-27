/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/11 17:35:22.063603
+ Revised: 	2026/12/27 03:43:37.087074
*/

//! One agent session: the adapter process, the threads that talk to it, and the state they share.
//!
//! Doesn't own: the protocol (`protocol.rs`, `engine.rs`) or how updates change the conversation
//! (`updates.rs`).

use std::{
    path::Path,
    process::{Command, Stdio},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicU64, Ordering},
        mpsc::{self, SyncSender, TrySendError},
    },
    thread::{self, JoinHandle},
};

use anyhow::{Context, Result, bail, ensure};

use super::{
    AgentSnapshot, AgentStatus, Provider,
    engine::{Control, Engine, EngineParts, Event, OptionChange},
    image_store::{ImageFolder, SessionImages},
    state::{SharedState, lock},
    texts::adapter,
    transport,
    words::Words,
};
use orin_process::ProcessTree;

mod carry;
mod controls;
mod pipes;
mod process;
mod shutdown;
mod spawn;
mod working_dir;

const QUEUE_CAPACITY: usize = 64;
const MAX_PROMPT_BYTES: usize = 131_072;

/// One ACP agent process and all of its streams and children.
pub struct AgentSession {
    events: SyncSender<Event>,
    pub(crate) state: SharedState,
    shutdown: Arc<AtomicBool>,
    tree: Arc<ProcessTree>,
    workers: Vec<JoinHandle<()>>,
    /// The adapter's processes were ended; until they are, each stop tries again.
    ended: bool,
    /// The adapter's own process, for tests that check it ends.
    #[cfg_attr(
        not(feature = "agent-fixture"),
        expect(
            dead_code,
            reason = "read only by the fixture tests, through `process_id`"
        )
    )]
    process_id: u32,
    /// The ticket the next option change gets.
    next_option: AtomicU64,
    /// Where the images of the conversation wait while the session is open: its own folder, and
    /// those of the sessions it carried the conversation on from. Deleted when it stops.
    images: Vec<ImageFolder>,
}

impl AgentSession {
    pub fn snapshot(&self) -> AgentSnapshot {
        lock(&self.state).clone()
    }

    /// The current state when it differs from `known`, the copy the caller already holds.
    /// A view polls many times a second; copying a long conversation each time only to find
    /// it unchanged would cost megabytes per poll.
    pub fn changed_snapshot(&self, known: &AgentSnapshot) -> Option<AgentSnapshot> {
        let state = lock(&self.state);
        (*state != *known).then(|| state.clone())
    }
    /// Give the session a name, shown in place of its first message; `None` takes it away.
    pub fn name(&self, title: Option<String>) {
        lock(&self.state).title = title;
    }

    /// The adapter's own process, for the fixture tests that check it ends.
    #[cfg(feature = "agent-fixture")]
    pub fn process_id(&self) -> u32 {
        self.process_id
    }
}
