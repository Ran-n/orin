// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 13:03:44.754999
//+ Revised: 	2026/11/24 07:48:23.505283
// -----------------------------------------------------------------------------

//! Judging a `.minisig` against the release keys: the one that made it, and the proof that the
//! file it covers is the one the signature names.

use super::{Parsed, SIGNATURE, global_message, key_id, parse, verifying_key};
use crate::release::UpdateError;
use crate::signature::hashes::Prehash;
use ed25519_dalek::{Signature, VerifyingKey};

/// A signature whose trusted comment is proven, and whose file is still to be checked.
#[derive(Debug, Eq, PartialEq)]
pub struct Accepted {
    key: VerifyingKey,
    signature: [u8; 64],
}

impl Accepted {
    /// Whether the signature is over the file whose BLAKE2b-512 hash is `prehash`.
    pub fn verify_file(&self, prehash: &Prehash) -> Result<(), UpdateError> {
        self.key
            .verify_strict(prehash, &Signature::from_bytes(&self.signature))
            .map_err(|_| UpdateError::Signature)
    }
}

/// Whether `text` (a `.minisig` file) was made by one of `keys` (hex) and its trusted comment
/// is exactly `comment`. A signature none of them made is refused as such; text that isn't a
/// signature is named as that; an unreadable key among good ones hides neither.
pub fn accept<K: AsRef<str>>(
    keys: &[K],
    comment: &str,
    text: &str,
) -> Result<Accepted, UpdateError> {
    let parsed = parse(text).ok_or(UpdateError::Parse(SIGNATURE))?;
    judge(keys, &parsed, comment)
}

fn judge<K: AsRef<str>>(
    keys: &[K],
    parsed: &Parsed,
    comment: &str,
) -> Result<Accepted, UpdateError> {
    let mut refusal = None;
    for key in keys {
        match verifying_key(key.as_ref()) {
            Ok(key) if made_by(&key, parsed) => return accepted(key, parsed, comment),
            // A readable key that didn't make it: the signature is refused as such.
            Ok(_) => refusal = Some(UpdateError::Signature),
            // An unreadable key is reported only when no readable key had its say.
            Err(error) if !matches!(refusal, Some(UpdateError::Signature)) => {
                refusal = Some(error);
            }
            Err(_) => {}
        }
    }
    Err(refusal.unwrap_or(UpdateError::Signature))
}

/// The proof for the key that made `parsed`, when the trusted comment is exactly `comment`.
fn accepted(key: VerifyingKey, parsed: &Parsed, comment: &str) -> Result<Accepted, UpdateError> {
    if parsed.comment != comment {
        return Err(UpdateError::Signature);
    }
    Ok(Accepted {
        key,
        signature: parsed.signature,
    })
}

/// Whether `key` made `parsed`: its key ID is the key's, and its second signature holds.
fn made_by(key: &VerifyingKey, parsed: &Parsed) -> bool {
    parsed.key_id == key_id(key)
        && key
            .verify_strict(
                &global_message(&parsed.signature, parsed.comment),
                &Signature::from_bytes(&parsed.global),
            )
            .is_ok()
}
