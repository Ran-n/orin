// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 21:40:32.764257
//+ Revised: 	2026/11/26 10:09:42.760480
// -----------------------------------------------------------------------------

//! The log file: opened for appending, and moved aside to `orin.log.1` whenever it passes its limit,
//! both at start-up and while the run writes to it.

#[cfg(test)]
mod tests;

use std::{
    fs::{self, File, OpenOptions},
    io::{self, Write},
    path::{Path, PathBuf},
};

pub const LOG_FILE_NAME: &str = "orin.log";

/// A log past this size is moved to `orin.log.1`, which replaces the one before, so at most about
/// twice this is kept.
pub const ROTATE_AT: u64 = 5 * 1024 * 1024;

/// The log file a run writes to.
#[derive(Debug)]
pub struct OpenedLog {
    pub file: RotatingFile,
    pub path: PathBuf,
    /// Why a full log couldn't be moved aside at start-up, when it couldn't: this run adds to it.
    pub unrotated: Option<io::Error>,
}

/// Open `orin.log` in `folder` (created if needed) for appending, moving a full one aside first.
pub fn open_log(folder: &Path) -> io::Result<OpenedLog> {
    fs::create_dir_all(folder)?;
    let path = folder.join(LOG_FILE_NAME);
    // A log some program holds open can't be moved; a log that grows on is better than none.
    let unrotated = rotate(&path).err();
    let file = RotatingFile::open(path.clone(), ROTATE_AT)?;
    Ok(OpenedLog {
        file,
        path,
        unrotated,
    })
}

/// An append-only log that is moved aside once it has `limit` bytes, and continues in a new file.
/// Several Orin windows may write to one, each with an object of its own.
#[derive(Debug)]
pub struct RotatingFile {
    path: PathBuf,
    /// `None` only while the file is closed for moving it aside, or after it couldn't be reopened.
    file: Option<File>,
    limit: u64,
    /// The length at which moving the file aside is tried: past `limit` once that failed.
    roll_at: u64,
    /// Why the full file couldn't be moved aside, not yet said in it.
    unmoved: Option<io::Error>,
}

impl RotatingFile {
    fn open(path: PathBuf, limit: u64) -> io::Result<Self> {
        let file = append(&path)?;
        Ok(Self {
            path,
            file: Some(file),
            limit,
            roll_at: limit,
            unmoved: None,
        })
    }

    /// The file this window has open, opened when it isn't.
    fn open_file(&mut self) -> io::Result<&mut File> {
        let file = match self.file.take() {
            Some(file) => file,
            None => append(&self.path)?,
        };
        Ok(self.file.insert(file))
    }

    /// The open file is full: continue in the one at `path`, moved aside first when that is full too.
    /// It isn't when another window has already done so.
    fn continue_in_live_file(&mut self) -> io::Result<()> {
        // Closed first: Windows won't move a file that is open.
        self.file = None;
        let length = length_of(&self.path)?;
        if length < self.limit {
            self.roll_at = self.limit;
        } else if length >= self.roll_at {
            self.roll(length);
        }
        self.open_file().map(drop)
    }

    /// Moves the full file aside. When that fails the same file goes on until it has grown by `limit`
    /// again, and the failure is said in it after the line being written: the log stays as complete
    /// as it can be. (Logging it the usual way would wait for this very file.)
    fn roll(&mut self, length: u64) {
        self.roll_at = self.limit;
        if let Err(error) = move_aside(&self.path) {
            self.roll_at += length;
            self.unmoved = Some(error);
        }
    }

    /// Say in the log why it couldn't be moved aside, as a line of its own kind.
    fn note_unmoved(&mut self) -> io::Result<()> {
        let Some(error) = self.unmoved.take() else {
            return Ok(());
        };
        let line = serde_json::json!({
            "timestamp": now(),
            "level": "WARN",
            "threadName": std::thread::current().name().unwrap_or_default(),
            "target": "orin::logging",
            "fields": {
                "message": "the full log could not be moved aside; it goes on growing",
                "error": error.to_string(),
            },
        });
        writeln!(self.open_file()?, "{line}")
    }
}

impl Write for RotatingFile {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        // Only a full file is ever moved aside, so one that isn't full is still the one at `path`.
        if self.open_file()?.metadata()?.len() >= self.limit {
            self.continue_in_live_file()?;
        }
        let written = self.open_file()?.write(bytes)?;
        self.note_unmoved()?;
        Ok(written)
    }

    fn flush(&mut self) -> io::Result<()> {
        match self.file.as_mut() {
            Some(file) => file.flush(),
            None => Ok(()),
        }
    }
}

/// The time as the log's other lines give it.
fn now() -> String {
    use tracing_subscriber::fmt::{
        format::Writer,
        time::{FormatTime, SystemTime},
    };
    let mut time = String::new();
    if SystemTime.format_time(&mut Writer::new(&mut time)).is_err() {
        time.clear();
    }
    time
}

fn append(path: &Path) -> io::Result<File> {
    OpenOptions::new().create(true).append(true).open(path)
}

/// Move `orin.log` to `orin.log.1` (replacing it) when it has passed `ROTATE_AT`, at start-up.
fn rotate(path: &Path) -> io::Result<()> {
    if length_of(path)? <= ROTATE_AT {
        return Ok(());
    }
    move_aside(path)
}

/// The length of the file at `path`; nothing when there is none.
fn length_of(path: &Path) -> io::Result<u64> {
    match fs::metadata(path) {
        Ok(metadata) => Ok(metadata.len()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(0),
        Err(error) => Err(error),
    }
}

/// Rename `path` to the name the previous log is kept under.
fn move_aside(path: &Path) -> io::Result<()> {
    let mut old = path.as_os_str().to_owned();
    old.push(".1");
    fs::rename(path, PathBuf::from(old))
}
