// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 08:42:22.029278
//+ Revised: 	2026/11/16 13:53:08.040202
// -----------------------------------------------------------------------------

//! Orin 0.3.0's signature check, copied word for word from `src/update/signature.rs` at the
//! `v0.3.0` tag (only the module layout differs). Never edit it to make a test pass: it stands
//! for the copies already in users' hands.

use crate::release::UpdateError;
use ed25519_dalek::{Signature, VerifyingKey};
use semver::Version;

pub const RELEASE_KEYS: [&str; 2] = [
    "43bc53fac2b823845a381106efe8ecf8ef37746d48b4ef648111e29e3950fbd8",
    "e8c96b1eb91d7f466bebbafa8c3e7eece4dd2d786a9c9445ab8a9e5fceae447a",
];

pub fn signature_name(asset: &str) -> String {
    format!("{asset}.sig")
}

pub fn statement(version: &Version, asset: &str, hash: &str) -> String {
    format!(
        "orin-release-v1\n{version}\n{asset}\n{}\n",
        hash.to_ascii_lowercase()
    )
}

pub fn verify(key: &str, statement: &str, signature: &str) -> Result<(), UpdateError> {
    let key = decode::<32>(key)
        .and_then(|bytes| VerifyingKey::from_bytes(&bytes).ok())
        .ok_or(UpdateError::Parse("the release key"))?;
    let signature = decode::<64>(signature.lines().next().unwrap_or_default())
        .map(|bytes| Signature::from_bytes(&bytes))
        .ok_or(UpdateError::Parse("the signature"))?;
    key.verify_strict(statement.as_bytes(), &signature)
        .map_err(|_| UpdateError::Signature)
}

fn decode<const N: usize>(text: &str) -> Option<[u8; N]> {
    let text = text.trim();
    if text.len() != 2 * N || !text.is_ascii() {
        return None;
    }
    let mut bytes = [0_u8; N];
    for (index, byte) in bytes.iter_mut().enumerate() {
        *byte = u8::from_str_radix(&text[2 * index..2 * index + 2], 16).ok()?;
    }
    Some(bytes)
}
