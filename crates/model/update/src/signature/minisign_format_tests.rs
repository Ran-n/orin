// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 08:42:21.876262
//+ Revised: 	2026/11/18 13:04:09.299729
// -----------------------------------------------------------------------------

//! Tests that what Orin writes is real minisign, and that any change to a release is refused.

use super::super::{encode, hashes::hashes_of, public_key as public_hex, sign_release, test_keys};
use super::file_tests::signed_as;
use super::tests::{FILE, expected, signed};
use super::*;

#[test]
fn contract_an_independent_minisign_verifier_accepts_what_orin_signs() {
    let (secret, public) = test_keys();
    let text = signed(&secret);
    let key = minisign_verify::PublicKey::from_base64(&public_key(&public).unwrap())
        .expect("the public key is in minisign's format");
    let signature = minisign_verify::Signature::decode(&text).expect("a minisign signature");
    assert_eq!(signature.trusted_comment(), expected());
    assert!(key.verify(FILE, &signature, false).is_ok());
    assert!(key.verify(b"other bytes", &signature, false).is_err());
    // Another version's signature of the same bytes carries another trusted comment.
    let older = minisign_verify::Signature::decode(&signed_as(&secret, "0.3.0")).unwrap();
    assert!(key.verify(FILE, &older, false).is_ok());
    assert_ne!(older.trusted_comment(), expected());
    // Someone else's key, in the same format, verifies nothing of ours.
    let stranger = public_key(&public_hex(&encode(&[8_u8; 32])).unwrap()).unwrap();
    let stranger = minisign_verify::PublicKey::from_base64(&stranger).unwrap();
    assert!(stranger.verify(FILE, &signature, false).is_err());
}

#[test]
fn unit_a_key_always_has_the_same_minisign_form() {
    let (secret, public) = test_keys();
    let form = public_key(&public).unwrap();
    assert_eq!(form.len(), 56, "42 bytes of base64");
    assert!(
        form.starts_with("RW"),
        "minisign keys start with RW: {form}"
    );
    assert_eq!(form, public_key(&public.to_uppercase()).unwrap());
    // Signing is deterministic: the same release always gets the same file.
    assert_eq!(signed(&secret), signed(&secret));
}

proptest::proptest! {
    /// Whatever is signed is accepted, and changing any one part of it is not.
    #[test]
    fn property_only_the_signed_release_is_accepted(
        seed in proptest::array::uniform32(proptest::num::u8::ANY),
        (major, minor, patch) in (0_u64..50, 0_u64..50, 0_u64..50),
        asset in "[a-z0-9._-]{1,40}",
        file in proptest::collection::vec(proptest::num::u8::ANY, 0..200),
        other in proptest::collection::vec(proptest::num::u8::ANY, 0..200),
    ) {
        let secret = encode(&seed);
        let keys = [public_hex(&secret).unwrap()];
        let version = Version::new(major, minor, patch);
        let hashes = hashes_of(&file);
        let text = sign_release(&secret, &version, &asset, &hashes).unwrap();
        let signed = comment(&version, &asset, &hashes.checksum);
        let accepted = accept(&keys, &signed, &text);
        proptest::prop_assert!(accepted.is_ok());
        proptest::prop_assert_eq!(accepted.unwrap().verify_file(&hashes.prehash), Ok(()));
        let newer = Version::new(major, minor, patch + 1);
        let renamed = format!("{asset}x");
        for changed in [
            comment(&newer, &asset, &hashes.checksum),
            comment(&version, &renamed, &hashes.checksum),
        ] {
            proptest::prop_assert_eq!(accept(&keys, &changed, &text), Err(UpdateError::Signature));
        }
        if other != file {
            let changed = comment(&version, &asset, &hashes_of(&other).checksum);
            proptest::prop_assert_eq!(accept(&keys, &changed, &text), Err(UpdateError::Signature));
            let accepted = accept(&keys, &signed, &text).unwrap();
            proptest::prop_assert_eq!(
                accepted.verify_file(&hashes_of(&other).prehash),
                Err(UpdateError::Signature)
            );
        }
    }
}
