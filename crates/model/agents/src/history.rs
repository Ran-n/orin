/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 09:08:09.939742
+ Revised: 	2026/12/02 16:35:24.059560
*/

//! A project's past agent sessions, as Orin records them so one can be reopened later: one line
//! per session (its agent, id, title, when it was last active, and how it reopens), never the
//! conversation, which the agent keeps. The record lives in `<data>/sessions/<BLAKE3 of the
//! project path>.json`, apart from the settings file, which syncs, because titles are the user's
//! own words.
//!
//! Doesn't own: when a session is recorded (the agent list) or how it reopens (`reopen.rs`).

#[cfg(test)]
mod tests;

use crate::{Provider, Reopen};
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
    time::{Duration, SystemTime, UNIX_EPOCH},
};

/// The most sessions kept per project; the least recently active drops off past it.
pub const MAX_RECORDS: usize = 100;
/// The folder of Orin's data folder that holds the records.
pub const FOLDER: &str = "sessions";
/// What a damaged record is renamed to end with, so it is kept for a look and a fresh one starts.
const SET_ASIDE: &str = "bad";
const TARGET: &str = "orin::agents";

/// One past session.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionRecord {
    pub provider: Provider,
    pub session_id: String,
    pub title: String,
    /// When it was last active, in seconds since 1970.
    pub last_active: u64,
    pub reopen: Reopen,
}

impl SessionRecord {
    /// How the session opens again; `None` for one whose agent can't.
    pub fn start(&self) -> Option<crate::Start> {
        crate::Start::again(self.reopen, self.session_id.clone())
    }

    fn is(&self, provider: Provider, session_id: &str) -> bool {
        self.provider == provider && self.session_id == session_id
    }
}

/// A session that was open when Orin last closed the project, to bring back when it opens.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OpenSession {
    pub provider: Provider,
    pub session_id: String,
    /// It was working, or waiting for an answer, when Orin closed: its step was cut off.
    #[serde(default)]
    pub interrupted: bool,
}

/// The sessions open when Orin last closed the project, in list order, and the one selected.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct OpenAtClose {
    pub sessions: Vec<OpenSession>,
    pub selected: Option<usize>,
}

/// What the file holds.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
struct Stored {
    /// Newest activity first.
    sessions: Vec<SessionRecord>,
    /// What to bring back when the project opens.
    open: OpenAtClose,
}

/// A project's record, read from and written to its file.
#[derive(Clone, Debug)]
pub struct History {
    path: PathBuf,
    stored: Stored,
}

/// Seconds since 1970 at `time`; 0 for a clock set before it.
pub fn seconds(time: SystemTime) -> u64 {
    time.duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_secs())
}

/// `<root>/<BLAKE3 of the project path>.json`: the path's bytes as the system spells them, so
/// each project folder has a file of its own without its name being written anywhere.
pub fn file_for(root: &Path, project: &Path) -> PathBuf {
    let hash = blake3::hash(project.as_os_str().as_encoded_bytes());
    root.join(format!("{}.json", hash.to_hex()))
}

impl History {
    /// The record of `project` under `root`: empty when there is none yet. A damaged file is set
    /// aside as `.bad` and a fresh record started, so one bad write never costs every later one.
    pub fn load(root: &Path, project: &Path) -> Result<Self> {
        let path = file_for(root, project);
        let stored = match fs::read(&path) {
            Ok(bytes) => parse_or_set_aside(&path, &bytes)?,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Stored::default(),
            Err(error) => {
                return Err(error).with_context(|| "The session history could not be read");
            }
        };
        Ok(Self { path, stored })
    }

    /// The sessions, newest activity first.
    pub fn sessions(&self) -> &[SessionRecord] {
        &self.stored.sessions
    }

    /// Record a session's latest activity: it moves to the top, replacing its older line, and the
    /// least recently active drops off past `MAX_RECORDS`.
    pub fn record(&mut self, record: SessionRecord) {
        let sessions = &mut self.stored.sessions;
        sessions.retain(|kept| !kept.is(record.provider, &record.session_id));
        sessions.insert(0, record);
        sessions.sort_by_key(|kept| std::cmp::Reverse(kept.last_active));
        sessions.truncate(MAX_RECORDS);
    }

    /// The sessions open when the project last closed, until they are taken.
    pub fn open_at_close(&self) -> &OpenAtClose {
        &self.stored.open
    }

    /// Remember the sessions open as the project closes.
    pub fn set_open(&mut self, open: OpenAtClose) {
        self.stored.open = open;
    }

    /// The sessions open when the project last closed, each with its record, now forgotten so
    /// they are brought back once: one without a record (never spoken to) has nothing to bring.
    pub fn take_open(&mut self) -> (Vec<(OpenSession, SessionRecord)>, Option<usize>) {
        let open = std::mem::take(&mut self.stored.open);
        let found = open
            .sessions
            .into_iter()
            .filter_map(|session| {
                let record = self
                    .stored
                    .sessions
                    .iter()
                    .find(|kept| kept.is(session.provider, &session.session_id))?
                    .clone();
                Some((session, record))
            })
            .collect();
        (found, open.selected)
    }

    /// Forget a session; `true` when it was recorded.
    pub fn remove(&mut self, provider: Provider, session_id: &str) -> bool {
        let before = self.stored.sessions.len();
        self.stored
            .sessions
            .retain(|kept| !kept.is(provider, session_id));
        self.stored.sessions.len() != before
    }

    /// Forget the sessions not active for `age` before `now`; `None` keeps them all.
    pub fn prune(&mut self, age: Option<Duration>, now: SystemTime) -> usize {
        let Some(age) = age else {
            return 0;
        };
        let oldest = seconds(now).saturating_sub(age.as_secs());
        let before = self.stored.sessions.len();
        self.stored
            .sessions
            .retain(|kept| kept.last_active >= oldest);
        before - self.stored.sessions.len()
    }

    /// Write the record atomically: a temporary file beside it, then renamed over it, so a crash
    /// mid-write leaves the old record whole.
    pub fn save(&self) -> Result<()> {
        let parent = self
            .path
            .parent()
            .context("The session history has no folder")?;
        fs::create_dir_all(parent).context("The session history's folder could not be made")?;
        let bytes = serde_json::to_vec_pretty(&self.stored)?;
        let mut temporary = tempfile::NamedTempFile::new_in(parent)
            .context("The session history could not be written")?;
        temporary.write_all(&bytes)?;
        temporary.as_file().sync_all()?;
        temporary
            .persist(&self.path)
            .map_err(|error| error.error)
            .context("The session history could not be saved")?;
        Ok(())
    }
}

/// The stored record, or a fresh one when the file is damaged, which is kept beside it.
fn parse_or_set_aside(path: &Path, bytes: &[u8]) -> Result<Stored> {
    match serde_json::from_slice(bytes) {
        Ok(stored) => Ok(stored),
        Err(error) => {
            let aside = path.with_extension(format!("json.{SET_ASIDE}"));
            tracing::warn!(target: TARGET, %error, file = %aside.display(), "damaged session history set aside; starting a fresh one");
            fs::rename(path, &aside)
                .context("The damaged session history could not be set aside")?;
            Ok(Stored::default())
        }
    }
}
