// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 08:42:21.250212
//+ Revised: 	2026/11/16 13:53:07.769595
// -----------------------------------------------------------------------------

//! The signature format of Orin 0.3.0, written for the copies of it still in users' hands.
//!
//! Orin 0.3.0 only knows `<asset>.sig`: an Ed25519 signature, as 128 hex digits, over a
//! four-line statement. Later versions read `<asset>.minisig` (see [`super::minisign`]). Until
//! the bridge ends, every release carries both files, so a 0.3.0 copy can still update itself;
//! once it has, it reads the new format.
//!
//! Only `orin-sign` uses this module. The app never accepts this format.
//!
//! A signature made here can't be passed off as a minisign one, nor the other way round. A
//! minisign file holds two signatures. The first is over a 64-byte hash, and a statement is
//! always longer than that. The second is over the first signature followed by a comment that
//! starts with `orin-release-v2` and has no line break, while a statement starts with
//! `orin-release-v1` and a line break.

use super::{decode, encode, signing_key};
use crate::release::UpdateError;
use ed25519_dalek::{Signature, Signer, VerifyingKey};
use semver::Version;

/// What a 0.3.0 signature covers: which file is which version's build for which system.
pub fn statement(version: &Version, asset: &str, hash: &str) -> String {
    format!(
        "orin-release-v1\n{version}\n{asset}\n{}\n",
        hash.to_ascii_lowercase()
    )
}

/// The text of a `.sig` file: `secret`'s signature over `statement`, in hex, and a line break.
pub fn sign(secret: &str, statement: &str) -> Result<String, UpdateError> {
    let signature = signing_key(secret)?.sign(statement.as_bytes());
    Ok(format!("{}\n", encode(&signature.to_bytes())))
}

/// Whether `signature` (the text of a `.sig` file) is over `statement` by any one of `keys`.
pub fn verify_any<K: AsRef<str>>(
    keys: &[K],
    statement: &str,
    signature: &str,
) -> Result<(), UpdateError> {
    let mut refusal = None;
    for key in keys {
        match verify(key.as_ref(), statement, signature) {
            Ok(()) => return Ok(()),
            Err(error @ UpdateError::Parse("the signature")) => return Err(error),
            Err(UpdateError::Signature) => refusal = Some(UpdateError::Signature),
            // An unreadable key is reported only when no readable key had its say.
            Err(error) => {
                refusal.get_or_insert(error);
            }
        }
    }
    Err(refusal.unwrap_or(UpdateError::Signature))
}

fn verify(key: &str, statement: &str, signature: &str) -> Result<(), UpdateError> {
    let key = decode::<32>(key)
        .and_then(|bytes| VerifyingKey::from_bytes(&bytes).ok())
        .ok_or(UpdateError::Parse("the release key"))?;
    let signature = decode::<64>(signature.lines().next().unwrap_or_default())
        .map(|bytes| Signature::from_bytes(&bytes))
        .ok_or(UpdateError::Parse("the signature"))?;
    key.verify_strict(statement.as_bytes(), &signature)
        .map_err(|_| UpdateError::Signature)
}

/// Orin 0.3.0's own check, copied word for word from `src/update/signature.rs` at the `v0.3.0`
/// tag. If what `sign` writes stops passing it, 0.3.0 copies can't update.
#[cfg(test)]
#[path = "orin_0_3_0.rs"]
mod orin_0_3_0;

#[cfg(test)]
mod tests {
    use super::super::{RELEASE_KEYS, public_key, test_keys};
    use super::*;

    const HASH: &str = "af1349b9f5f9a1a6a0404dea36dcc9499bcb25c9adc112b7cc9a93cae41f3262";

    fn v(text: &str) -> Version {
        Version::parse(text).unwrap()
    }

    #[test]
    fn contract_orin_0_3_0_accepts_what_the_bridge_signs() {
        let (secret, public) = test_keys();
        let version = v("0.4.0");
        let asset = "orin-0.4.0-windows-x86_64.exe";
        let signature = sign(&secret, &statement(&version, asset, HASH)).unwrap();
        let old_statement = orin_0_3_0::statement(&version, asset, HASH);
        assert_eq!(
            orin_0_3_0::verify(&public, &old_statement, &signature),
            Ok(())
        );
        // The file name 0.3.0 asks for, and the keys it trusts, are still the ones in use.
        assert_eq!(
            orin_0_3_0::signature_name(asset),
            crate::target::bridge_signature_name(asset)
        );
        assert_eq!(orin_0_3_0::RELEASE_KEYS, RELEASE_KEYS);
    }

    #[test]
    fn unit_a_bridge_signature_verifies_only_its_own_statement_and_key() {
        let (secret, public) = test_keys();
        let signed = statement(&v("0.3.0"), "orin-0.3.0-linux-x86_64", HASH);
        let signature = sign(&secret, &signed).unwrap();
        assert_eq!(verify_any(&[&public], &signed, &signature), Ok(()));
        for other in [
            statement(&v("0.2.0"), "orin-0.3.0-linux-x86_64", HASH),
            statement(&v("0.3.0"), "orin-0.3.0-windows-x86_64.exe", HASH),
            statement(
                &v("0.3.0"),
                "orin-0.3.0-linux-x86_64",
                &HASH.replace('a', "b"),
            ),
        ] {
            assert_eq!(
                verify_any(&[&public], &other, &signature),
                Err(UpdateError::Signature)
            );
        }
        let stranger = public_key(&encode(&[8_u8; 32])).unwrap();
        assert_eq!(
            verify_any(&[&stranger], &signed, &signature),
            Err(UpdateError::Signature)
        );
    }

    #[test]
    fn unit_malformed_bridge_keys_and_signatures_are_named() {
        let (secret, public) = test_keys();
        let signed = statement(&v("0.3.0"), "orin", HASH);
        let signature = sign(&secret, &signed).unwrap();
        for bad in ["", "not hex", &signature[..100]] {
            assert_eq!(
                verify_any(&[&public], &signed, bad),
                Err(UpdateError::Parse("the signature")),
                "{bad:?}"
            );
        }
        assert_eq!(
            verify_any(&["abc"], &signed, &signature),
            Err(UpdateError::Parse("the release key"))
        );
        // One unreadable key among good ones hides neither a valid signature nor a refusal.
        assert_eq!(
            verify_any(&["abc", public.as_str()], &signed, &signature),
            Ok(())
        );
        let none: [&str; 0] = [];
        assert_eq!(
            verify_any(&none, &signed, &signature),
            Err(UpdateError::Signature)
        );
        assert_eq!(
            sign("abc", &signed),
            Err(UpdateError::Parse("the secret key"))
        );
    }
}
