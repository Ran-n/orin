// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 13:03:43.087850
//+ Revised: 	2026/11/18 13:03:43.087850
// -----------------------------------------------------------------------------

//! Proving a download: the signed checksum that vouches for it, and the check that the saved file
//! matches that checksum and the release key's signature.

use super::Proof;
use crate::release::{Asset, UpdateError};
use crate::signature::hashes::Hashes;
use crate::signature::minisign::{self, Accepted};
use crate::source::Http;

/// A `.b3` file is one line: 64 hex digits, two spaces, and the file name.
const MAX_CHECKSUM: u64 = 1024;
/// A `.minisig` file is four short lines, well under this.
const MAX_SIGNATURE: u64 = 1024;
/// A BLAKE3 hash in hex digits.
const HASH_LENGTH: usize = 64;
const PLAIN_TEXT: &str = "text/plain";

/// The checksum the release publishes for `asset`, with the signature that vouches for it.
/// Nothing is returned unless one of the release keys signed that checksum for this version
/// and asset.
pub(super) fn signed_checksum(
    http: &Http,
    asset: &Asset,
    proof: &Proof,
) -> Result<(String, Accepted), UpdateError> {
    let expected = expected_hash(&http.text(&proof.checksum.url, PLAIN_TEXT, MAX_CHECKSUM)?)?;
    let signature = http.text(&proof.signature.url, PLAIN_TEXT, MAX_SIGNATURE)?;
    let comment = minisign::comment(proof.version, &asset.name, &expected);
    let accepted = minisign::accept(proof.keys, &comment, &signature).inspect_err(|error| {
        tracing::error!(target: "orin::update", asset = %asset.name, %error, "Update signature refused");
    })?;
    Ok((expected, accepted))
}

/// The saved file must be the one the checksum names and the signature covers.
pub(super) fn verify(
    asset: &Asset,
    expected: &str,
    accepted: &Accepted,
    actual: &Hashes,
) -> Result<(), UpdateError> {
    if !actual.checksum.eq_ignore_ascii_case(expected) {
        tracing::error!(target: "orin::update", asset = %asset.name, "Update download didn't match its checksum");
        return Err(UpdateError::Checksum);
    }
    accepted.verify_file(&actual.prehash).inspect_err(|error| {
        tracing::error!(target: "orin::update", asset = %asset.name, %error, "Update download isn't the signed file");
    })
}

/// The hash in a `b3sum` line: the first 64 characters of the first line, which must be hex.
fn expected_hash(text: &str) -> Result<String, UpdateError> {
    let line = text.lines().next().unwrap_or_default();
    let hash: String = line.chars().take(HASH_LENGTH).collect();
    if hash.len() == HASH_LENGTH && hash.chars().all(|c| c.is_ascii_hexdigit()) {
        Ok(hash)
    } else {
        Err(UpdateError::Parse("the checksum"))
    }
}
