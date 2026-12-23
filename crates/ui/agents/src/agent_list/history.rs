/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 09:37:52.079479
+ Revised: 	2026/12/23 17:25:51.342261
*/

//! The open project's past sessions (the history button): read off the UI thread when the project
//! opens, a session recorded when it has been spoken to and again after each turn, and written
//! back off the UI thread.
//!
//! Doesn't own: the record and its file (`orin_agents::history`) or the menu that lists it
//! (`orin-ui-workspace` `menus/history_menu.rs`).

mod ago;

pub use ago::last_active;

use super::AgentList;
use crate::{events::Event, shared::SharedAccess, shell_data::ShellFolder};
use gpui::{App, Context};
use orin_agents::{
    AgentStatus, Provider,
    history::{self, History, SessionRecord},
};
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    time::SystemTime,
};

const TARGET: &str = "orin::agents";

/// The history of the open project, and what is needed to keep it.
#[derive(Default)]
pub struct HistoryState {
    /// `<data>/sessions`; `None` without a data folder, when nothing is recorded.
    root: Option<PathBuf>,
    /// The open project's record once read, with the project generation it belongs to.
    pub(super) loaded: Option<(u64, History)>,
    /// How many messages each session had when last recorded, so a poll that brings nothing new
    /// writes nothing.
    recorded: HashMap<(Provider, String), usize>,
    /// The newest write so far: an older one that finishes later doesn't overwrite it.
    writes: Arc<Mutex<u64>>,
    next_write: u64,
}

impl HistoryState {
    /// The state another project starts with, its records kept in the same folder.
    pub(super) fn for_another_project(&self) -> Self {
        Self {
            root: self.root.clone(),
            ..Self::default()
        }
    }

    /// The project's past sessions, newest first; empty until read.
    pub fn sessions(&self) -> &[SessionRecord] {
        self.loaded
            .as_ref()
            .map_or(&[], |(_, history)| history.sessions())
    }
}

/// Which sessions are recorded: those whose turn is over, or, as the project closes, any.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Turn {
    Over,
    Any,
}

/// The line for a session spoken to that changed since it was last recorded, with its number of
/// messages; only one whose agent can open it again.
fn unrecorded(
    state: &HistoryState,
    (provider, snapshot): (Provider, &orin_agents::AgentSnapshot),
    turn: Turn,
) -> Option<(SessionRecord, usize)> {
    let over = turn == Turn::Any || snapshot.status == AgentStatus::Ready;
    if !snapshot.reopen.can() || !over || !snapshot.has_spoken() {
        return None;
    }
    let id = snapshot.session_id.clone()?;
    let messages = snapshot.messages.len();
    let known = state.recorded.get(&(provider, id.clone()));
    let record = SessionRecord {
        provider,
        session_id: id,
        title: snapshot.task_title().unwrap_or_default(),
        last_active: history::seconds(SystemTime::now()),
        reopen: snapshot.reopen,
    };
    (known != Some(&messages)).then_some((record, messages))
}

/// `<data>/sessions`, beside `<data>/chats`.
pub fn root_beside(chats: &Path) -> PathBuf {
    chats.with_file_name(history::FOLDER)
}

impl AgentList {
    /// Where the records are kept, beside the chats' folder.
    pub fn set_history_root(&mut self, root: Option<PathBuf>) {
        self.history.root = root;
    }

    /// The project's past sessions, newest first.
    pub fn past_sessions(&self) -> &[SessionRecord] {
        self.history.sessions()
    }

    /// The project changed: forget the last one's record and read this one's off the UI thread.
    pub(super) fn read_history(&mut self, folder: Option<&ShellFolder>, cx: &mut Context<Self>) {
        self.history.loaded = None;
        self.history.recorded.clear();
        let (Some(root), Some(folder)) = (self.history.root.clone(), folder.cloned()) else {
            return;
        };
        let sender = self.sender.clone();
        self.submit(
            move || {
                let result = History::load(&root, &folder.root);
                let event = Event::History {
                    generation: folder.generation,
                    result,
                };
                if sender.send(event).is_err() {
                    tracing::debug!(target: TARGET, "Workspace closed while reading the session history");
                }
            },
            cx,
        );
    }

    /// The record of the project opened as `generation` was read: kept when that project is
    /// still open, shown or set aside, its sessions past the chosen age left out.
    pub fn history_read(
        &mut self,
        generation: u64,
        result: anyhow::Result<History>,
        cx: &mut Context<Self>,
    ) {
        match self.aside_with(generation) {
            Some(place) => self.in_background(place, cx, |list, cx| {
                list.take_history(generation, result, cx)
            }),
            None => self.take_history(generation, result, cx),
        }
    }

    fn take_history(
        &mut self,
        generation: u64,
        result: anyhow::Result<History>,
        cx: &mut Context<Self>,
    ) {
        if self.folder.as_ref().map(|folder| folder.generation) != Some(generation) {
            return;
        }
        match result {
            Ok(mut history) => {
                let age = self.settings(cx).agent_chat.hide_history_after.age();
                let pruned = history.prune(age, SystemTime::now()) > 0;
                let open = !history.open_at_close().sessions.is_empty();
                self.restore_open(&mut history, cx);
                if pruned || open {
                    self.write_history(&history, cx);
                }
                self.history.loaded = Some((generation, history));
            }
            Err(error) => {
                tracing::error!(target: TARGET, error = %format!("{error:#}"), "session history could not be read");
                self.fail(format!("{error:#}"), cx);
            }
        }
        cx.notify();
    }

    /// Record each project session spoken to since it was last recorded, once its turn is over,
    /// and write the history when one was.
    pub(super) fn record_sessions(&mut self, cx: &mut Context<Self>) {
        if self.note_sessions(Turn::Over, cx) {
            let copy = self
                .history
                .loaded
                .as_ref()
                .map(|(_, history)| history.clone());
            if let Some(copy) = copy {
                self.write_history(&copy, cx);
            }
        }
    }

    /// Have the session `id` recorded again, as its name changed though its messages didn't.
    pub(super) fn rerecord(&mut self, provider: Provider, id: &str) {
        self.history.recorded.remove(&(provider, id.to_owned()));
    }

    /// Put the sessions spoken to since they were last recorded in the history, in memory only;
    /// `true` when one was. At `Turn::Any`, as the project closes, a turn still running counts.
    pub(super) fn note_sessions(&mut self, turn: Turn, cx: &App) -> bool {
        if self.history.loaded.is_none() {
            return false;
        }
        let noted: Vec<(SessionRecord, usize)> = self
            .project_sessions()
            .iter()
            .filter_map(|tab| {
                let snapshot = &tab.view.read(cx).snapshot;
                unrecorded(&self.history, (tab.provider, snapshot), turn)
            })
            .collect();
        let changed = !noted.is_empty();
        for (record, messages) in noted {
            let key = (record.provider, record.session_id.clone());
            self.history.recorded.insert(key, messages);
            if let Some((_, history)) = &mut self.history.loaded {
                history.record(record);
            }
        }
        changed
    }

    /// Write `history` off the UI thread; a failure is logged and shown.
    pub(super) fn write_history(&mut self, history: &History, cx: &mut Context<Self>) {
        self.history.next_write += 1;
        let (number, newest) = (self.history.next_write, self.history.writes.clone());
        let (history, sender) = (history.clone(), self.sender.clone());
        self.submit(
            move || {
                let mut written = newest.lock().unwrap_or_else(|poison| poison.into_inner());
                if *written > number {
                    return;
                }
                *written = number;
                if let Err(error) = history.save() {
                    let reason = format!("{error:#}");
                    tracing::error!(target: TARGET, error = %reason, "session history could not be saved");
                    if sender.send(Event::HistorySaved(Err(reason))).is_err() {
                        tracing::debug!(target: TARGET, "Workspace closed while saving the session history");
                    }
                }
            },
            cx,
        );
    }
}
