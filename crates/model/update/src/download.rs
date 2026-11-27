// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/12 22:43:37.940661
//+ Revised: 	2026/11/24 07:48:16.315477
// -----------------------------------------------------------------------------

//! Downloading a release binary and proving it is the one the release published.

mod proof;
mod transfer;

use crate::cancel::Cancel;
use crate::release::{Asset, UpdateError};
use crate::source::Http;
use proof::{signed_checksum, verify};
use std::{
    path::Path,
    time::{Duration, Instant},
};
use tempfile::NamedTempFile;
use transfer::{Watch, save_body};

/// Larger than any Orin binary will be; stops a bad server from filling the disk.
pub const MAX_DOWNLOAD: u64 = 200 * 1024 * 1024;
/// A server that keeps trickling bytes (each within the per-read timeout) is given up on after
/// this long; at the size cap that is still above 110 KiB/s.
pub const MAX_DOWNLOAD_TIME: Duration = Duration::from_secs(30 * 60);
/// Every temporary download starts with this, so leftovers can be told from anything else.
pub const PREFIX: &str = "orin-update-";

/// What proves a download is intact and the maintainer's: the release's `.b3` and `.minisig`
/// files, the version it is offered as, and the public keys (hex) one of which must have
/// signed it.
#[derive(Clone, Copy, Debug)]
pub struct Proof<'a> {
    pub checksum: &'a Asset,
    pub signature: &'a Asset,
    pub version: &'a semver::Version,
    pub keys: &'a [String],
}

/// One release binary to fetch: the asset, what proves it, and the folder it is saved in.
#[derive(Clone, Copy, Debug)]
pub struct Download<'a> {
    pub asset: &'a Asset,
    pub proof: Proof<'a>,
    pub dir: &'a Path,
}

/// Stream the asset into a temporary file in the download's folder while hashing it, and keep
/// it only when its BLAKE3 hash matches the checksum in the proof and the release key's
/// signature covers its bytes. The checksum itself is only believed when the release key signed
/// it for this version and asset, which is checked before a byte of the binary is fetched.
/// `progress` gets the bytes read and the declared size.
/// A request on `cancel` stops between chunks; the temporary file is deleted whenever this fails.
pub fn download(
    http: &Http,
    download: Download,
    cancel: &Cancel,
    progress: impl FnMut(u64, Option<u64>),
) -> Result<NamedTempFile, UpdateError> {
    let watch = Watch::new(cancel, Instant::now(), MAX_DOWNLOAD_TIME);
    download_watched(http, download, &watch, progress)
}

/// [`download`], ended early by whatever `watch` says.
fn download_watched(
    http: &Http,
    download: Download,
    watch: &Watch,
    progress: impl FnMut(u64, Option<u64>),
) -> Result<NamedTempFile, UpdateError> {
    let asset = download.asset;
    tracing::info!(target: "orin::update", asset = %asset.name, "Update download started");
    let (expected, accepted) = signed_checksum(http, asset, &download.proof)?;
    let (file, read, actual) = save_body(http, &download, watch, progress)?;
    verify(asset, &expected, &accepted, &actual)?;
    tracing::info!(target: "orin::update", asset = %asset.name, bytes = read, "Update download verified");
    Ok(file)
}

#[cfg(test)]
mod tests;
