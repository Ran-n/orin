// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/14 12:09:01.791321
//+ Revised: 	2026/11/16 08:42:22.680632
// -----------------------------------------------------------------------------

//! Proving a release was published by Orin's maintainer, not only by whoever controls a forge.
//!
//! A `.b3` checksum comes from the same release as the binary, so it only catches a damaged
//! download. Each asset also has a `.minisig`: an Ed25519 signature in minisign's format, made
//! with a key that never leaves the maintainer's machine. It covers the file's bytes and a
//! comment naming the version, the asset and its BLAKE3 hash. The version and name are signed
//! too, so a genuine older binary, or another system's, can't be offered in place of the one
//! the release names.
//!
//! - [`minisign`]: the format the updater reads and anyone can check with `minisign`.
//! - [`bridge`]: Orin 0.3.0's own format, still written for the copies of it in use.
//! - [`hashes`]: the two hashes of a file that the proof rests on.

pub mod bridge;
pub mod hashes;
pub mod minisign;

use super::release::UpdateError;
use ed25519_dalek::SigningKey;
use hashes::Hashes;
use semver::Version;

/// The public halves of the release keys, in hex; a release signed by either is trusted.
/// Releases are signed with the first. The second is a backup whose secret half is kept apart
/// and never used day to day: if the first is lost or stolen, a release signed with the backup
/// still reaches every user, and can carry a new pair of keys that leaves the old one out.
///
/// The first is also the only key Orin 0.3.0 copies can be reached with (see [`bridge`]), so
/// it must not change while the bridge lasts.
pub const RELEASE_KEYS: [&str; 2] = [
    "43bc53fac2b823845a381106efe8ecf8ef37746d48b4ef648111e29e3950fbd8",
    "e8c96b1eb91d7f466bebbafa8c3e7eece4dd2d786a9c9445ab8a9e5fceae447a",
];

/// The keys a download may be signed with. Debug builds honour `ORIN_UPDATE_KEY`, so tests can
/// sign their own releases; a release build only trusts the keys it was compiled with.
pub fn release_keys() -> Vec<String> {
    if cfg!(debug_assertions)
        && let Ok(key) = std::env::var("ORIN_UPDATE_KEY")
    {
        return vec![key];
    }
    RELEASE_KEYS.iter().map(|key| (*key).to_owned()).collect()
}

/// The text of the `.minisig` file for `asset`, the build of `version` whose hashes are
/// `hashes`, signed with `secret`.
pub fn sign_release(
    secret: &str,
    version: &Version,
    asset: &str,
    hashes: &Hashes,
) -> Result<String, UpdateError> {
    minisign::sign(
        secret,
        &minisign::comment(version, asset, &hashes.checksum),
        &hashes.prehash,
    )
}

/// A new secret key, in hex, from the system's random source.
pub fn generate() -> Result<String, UpdateError> {
    let mut seed = [0_u8; 32];
    getrandom::fill(&mut seed)
        .map_err(|error| UpdateError::Io(format!("the system gave no random bytes ({error})")))?;
    Ok(encode(&seed))
}

/// The public key, in hex, that verifies what `secret` signs.
pub fn public_key(secret: &str) -> Result<String, UpdateError> {
    Ok(encode(signing_key(secret)?.verifying_key().as_bytes()))
}

/// What a secret key that isn't one is reported as missing, in [`UpdateError::Parse`].
pub const SECRET_KEY: &str = "the secret key";

fn signing_key(secret: &str) -> Result<SigningKey, UpdateError> {
    decode::<32>(secret)
        .map(|seed| SigningKey::from_bytes(&seed))
        .ok_or(UpdateError::Parse(SECRET_KEY))
}

fn encode(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// `text` (surrounding white space ignored) as exactly `N` bytes of hex.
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

/// A fixed key pair for tests: `(secret, public)`.
#[cfg(test)]
pub(crate) fn test_keys() -> (String, String) {
    let secret = encode(&[7_u8; 32]);
    let public = public_key(&secret).unwrap();
    (secret, public)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unit_generated_keys_differ_and_sign() {
        let first = generate().unwrap();
        let second = generate().unwrap();
        assert_ne!(first, second);
        let hashes = hashes::hashes_of(b"a build");
        let version = Version::new(1, 0, 0);
        let text = sign_release(&first, &version, "orin", &hashes).unwrap();
        let comment = minisign::comment(&version, "orin", &hashes.checksum);
        let accepted = minisign::accept(&[public_key(&first).unwrap()], &comment, &text).unwrap();
        assert_eq!(accepted.verify_file(&hashes.prehash), Ok(()));
    }

    #[test]
    fn unit_malformed_secret_keys_are_named() {
        let hashes = hashes::hashes_of(b"a build");
        assert_eq!(
            sign_release("abc", &Version::new(1, 0, 0), "orin", &hashes),
            Err(UpdateError::Parse(SECRET_KEY))
        );
        assert_eq!(public_key("zz"), Err(UpdateError::Parse(SECRET_KEY)));
        assert_eq!(
            public_key(&"é".repeat(32)),
            Err(UpdateError::Parse(SECRET_KEY))
        );
    }

    #[test]
    fn unit_the_embedded_release_keys_are_valid_and_distinct() {
        for key in RELEASE_KEYS {
            assert!(minisign::public_key(key).is_ok(), "{key} is a public key");
        }
        assert_ne!(
            RELEASE_KEYS[0], RELEASE_KEYS[1],
            "the backup is its own key"
        );
    }
}
