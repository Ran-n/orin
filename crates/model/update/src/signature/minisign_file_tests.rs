// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 13:03:45.158537
//+ Revised: 	2026/11/18 14:51:07.230794
// -----------------------------------------------------------------------------

//! Tests of what the file check accepts: a changed file is refused where it changed, and a proven comment never
//! stands in for the file's own proof.

use super::super::{encode, hashes::hashes_of, public_key as public_hex, sign_release, test_keys};
use super::tests::{ASSET, FILE, expected, lines, signed, v};
use super::*;

#[test]
fn unit_a_changed_file_is_refused_at_the_part_that_changed() {
    let (secret, public) = test_keys();
    let text = signed(&secret);
    let [untrusted, first, trusted, global] = lines(&text);
    // The untrusted comment isn't signed: changing it changes nothing.
    let relabelled = format!("untrusted comment: anything\n{first}\n{trusted}\n{global}\n");
    assert!(accept(&[&public], &expected(), &relabelled).is_ok());
    // Windows line breaks, as a forge or an editor may add, are still read.
    assert!(accept(&[&public], &expected(), &text.replace('\n', "\r\n")).is_ok());
    // A trusted comment the key never signed, even when it is the one expected.
    // Each second signature covers its own first signature and comment, so parts of two
    // genuine files can't be mixed.
    let other_bytes = sign(&secret, &expected(), &hashes_of(b"other bytes").prehash).unwrap();
    let [_, other_first, _, _] = lines(&other_bytes);
    let [_, _, _, other_global] = lines(&signed_as(&secret, "0.3.0"));
    for forged in [
        format!("{untrusted}\n{other_first}\n{trusted}\n{global}\n"),
        format!("{untrusted}\n{first}\n{trusted}\n{other_global}\n"),
    ] {
        assert_eq!(
            accept(&[&public], &expected(), &forged),
            Err(UpdateError::Signature)
        );
    }
    // Another key's ID on this key's signature: minisign would refuse it, so Orin does too.
    let mut bytes = STANDARD.decode(&first).unwrap();
    bytes[2] ^= 1;
    let renumbered = format!(
        "{untrusted}\n{}\n{trusted}\n{global}\n",
        STANDARD.encode(bytes)
    );
    assert_eq!(
        accept(&[&public], &expected(), &renumbered),
        Err(UpdateError::Signature)
    );
}

/// [`FILE`] published as [`ASSET`], signed as another version.
pub(super) fn signed_as(secret: &str, version: &str) -> String {
    sign_release(secret, &v(version), ASSET, &hashes_of(FILE)).unwrap()
}

#[test]
fn unit_a_proven_comment_over_a_first_signature_for_other_bytes_fails_the_file_check() {
    // Only the key's holder can make this, but the file check must still stand on its own.
    let (secret, public) = test_keys();
    let text = sign(&secret, &expected(), &hashes_of(b"other bytes").prehash).unwrap();
    let accepted = accept(&[&public], &expected(), &text).unwrap();
    assert_eq!(
        accepted.verify_file(&hashes_of(FILE).prehash),
        Err(UpdateError::Signature)
    );
}

#[test]
fn unit_either_trusted_key_is_enough_and_no_key_trusts_nothing() {
    let (primary, primary_public) = test_keys();
    let backup = encode(&[9_u8; 32]);
    let backup_public = public_hex(&backup).unwrap();
    let trusted = [primary_public.clone(), backup_public.clone()];
    // The everyday key, and the backup that takes over when it is lost.
    for secret in [&primary, &backup] {
        assert!(accept(&trusted, &expected(), &signed(secret)).is_ok());
    }
    // Once a build leaves a key out, that key's signatures stop counting.
    let old = signed(&primary);
    assert_eq!(
        accept(&[backup_public], &expected(), &old),
        Err(UpdateError::Signature)
    );
    let none: [&str; 0] = [];
    assert_eq!(
        accept(&none, &expected(), &old),
        Err(UpdateError::Signature)
    );
    // One unreadable key among good ones doesn't hide a valid signature or a refusal.
    for mixed in [
        ["abc".to_owned(), primary_public.clone()],
        [primary_public, "abc".to_owned()],
    ] {
        assert!(accept(&mixed, &expected(), &old).is_ok());
        let stranger = signed(&encode(&[3_u8; 32]));
        assert_eq!(
            accept(&mixed, &expected(), &stranger),
            Err(UpdateError::Signature)
        );
    }
}
