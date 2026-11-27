// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 13:03:43.605202
//+ Revised: 	2026/11/24 07:48:16.805962
// -----------------------------------------------------------------------------

//! Streaming a release binary into a temporary file, hashing it as it goes, and ending the
//! transfer early when the user cancels or it takes too long.

use super::{Download, MAX_DOWNLOAD, PREFIX};
use crate::cancel::Cancel;
use crate::release::UpdateError;
use crate::signature::hashes::{FileHasher, Hashes};
use crate::source::{Http, read_failure};
use std::{
    io::{Read, Write},
    time::{Duration, Instant},
};
use tempfile::NamedTempFile;

/// How much of the download is read at a time.
const CHUNK: usize = 64 * 1024;

/// What ends a download early: the user's cancel, or taking longer than `limit`.
pub(super) struct Watch<'a> {
    pub(super) cancel: &'a Cancel,
    pub(super) started: Instant,
    pub(super) limit: Duration,
}

impl<'a> Watch<'a> {
    pub(super) fn new(cancel: &'a Cancel, started: Instant, limit: Duration) -> Self {
        Self {
            cancel,
            started,
            limit,
        }
    }

    fn check(&self) -> Result<(), UpdateError> {
        if self.cancel.requested() {
            tracing::info!(target: "orin::update", "Update download cancelled");
            return Err(UpdateError::Cancelled);
        }
        if self.started.elapsed() > self.limit {
            let minutes = self.limit.as_secs() / 60;
            tracing::warn!(target: "orin::update", minutes, "Update download took too long");
            let reason = format!("the download took longer than {minutes} minutes");
            return Err(UpdateError::Network(reason));
        }
        Ok(())
    }
}

/// Streams the download's asset into a new temporary file in its folder, hashing it on the way.
/// Returns the file, the bytes read, and the hashes; the caller decides whether they are the
/// signed ones.
pub(super) fn save_body(
    http: &Http,
    download: &Download,
    watch: &Watch,
    mut progress: impl FnMut(u64, Option<u64>),
) -> Result<(NamedTempFile, u64, Hashes), UpdateError> {
    let dir = download.dir;
    let (length, mut body) = http.stream(&download.asset.url)?;
    if length.is_some_and(|length| length > MAX_DOWNLOAD) {
        return Err(too_large());
    }
    std::fs::create_dir_all(dir).map_err(io)?;
    let mut file = tempfile::Builder::new()
        .prefix(PREFIX)
        .tempfile_in(dir)
        .map_err(io)?;
    let (read, actual) = copy(&mut body, &mut file, watch, |read| progress(read, length))?;
    file.as_file().sync_all().map_err(io)?;
    Ok((file, read, actual))
}

/// Write `body` to `file` chunk by chunk while hashing it; `progress` gets the bytes so far.
fn copy(
    body: &mut impl Read,
    file: &mut NamedTempFile,
    watch: &Watch,
    mut progress: impl FnMut(u64),
) -> Result<(u64, Hashes), UpdateError> {
    let mut hasher = FileHasher::default();
    let mut buffer = vec![0_u8; CHUNK];
    let mut read = 0_u64;
    loop {
        let count = read_chunk(body, &mut buffer, watch)?;
        if count == 0 {
            return Ok((read, hasher.finish()));
        }
        read = within_limit(read + count as u64)?;
        hasher.update(&buffer[..count]);
        file.write_all(&buffer[..count]).map_err(io)?;
        progress(read);
    }
}

/// The next piece of the body, after checking the download may go on; zero bytes is the end.
fn read_chunk(
    body: &mut impl Read,
    buffer: &mut [u8],
    watch: &Watch,
) -> Result<usize, UpdateError> {
    watch.check()?;
    body.read(buffer).map_err(read_failure)
}

/// The running total, if it is still within the size cap.
fn within_limit(total: u64) -> Result<u64, UpdateError> {
    if total > MAX_DOWNLOAD {
        return Err(too_large());
    }
    Ok(total)
}

fn too_large() -> UpdateError {
    UpdateError::TooLarge(MAX_DOWNLOAD >> 20)
}

fn io(error: std::io::Error) -> UpdateError {
    UpdateError::Io(format!("the download couldn't be saved ({})", error.kind()))
}
