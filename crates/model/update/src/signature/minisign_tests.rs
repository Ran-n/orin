// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 08:42:21.728157
//+ Revised: 	2026/11/18 13:04:09.604062
// -----------------------------------------------------------------------------

//! Tests of the minisign format: what the updater accepts, and that the real format is written.

use super::super::{encode, hashes::hashes_of, public_key as public_hex, sign_release, test_keys};
use super::*;

pub(super) const FILE: &[u8] = b"a release binary";
pub(super) const ASSET: &str = "orin-0.4.0-linux-x86_64";

pub(super) fn v(text: &str) -> Version {
    Version::parse(text).unwrap()
}

/// The `.minisig` text `secret` makes for [`FILE`] published as [`ASSET`], version 0.4.0.
pub(super) fn signed(secret: &str) -> String {
    sign_release(secret, &v("0.4.0"), ASSET, &hashes_of(FILE)).unwrap()
}

/// The trusted comment the updater expects for [`FILE`] published as [`ASSET`], version 0.4.0.
pub(super) fn expected() -> String {
    comment(&v("0.4.0"), ASSET, &hashes_of(FILE).checksum)
}

/// The four lines of a `.minisig` text.
pub(super) fn lines(text: &str) -> [String; 4] {
    let lines: Vec<String> = text.lines().map(str::to_owned).collect();
    lines.try_into().expect("a .minisig has four lines")
}

#[test]
fn unit_a_signature_is_accepted_only_for_its_own_comment_file_and_key() {
    let (secret, public) = test_keys();
    let text = signed(&secret);
    let accepted = accept(&[&public], &expected(), &text).unwrap();
    assert_eq!(accepted.verify_file(&hashes_of(FILE).prehash), Ok(()));
    // An older genuine build, another system's build, or other bytes: all refused.
    let checksum = hashes_of(FILE).checksum;
    for other in [
        comment(&v("0.3.0"), ASSET, &checksum),
        comment(&v("0.4.0"), "orin-0.4.0-windows-x86_64.exe", &checksum),
        comment(&v("0.4.0"), ASSET, &hashes_of(b"other bytes").checksum),
    ] {
        assert_eq!(
            accept(&[&public], &other, &text),
            Err(UpdateError::Signature)
        );
    }
    assert_eq!(
        accepted.verify_file(&hashes_of(b"other bytes").prehash),
        Err(UpdateError::Signature)
    );
    let stranger = public_hex(&encode(&[8_u8; 32])).unwrap();
    assert_eq!(
        accept(&[&stranger], &expected(), &text),
        Err(UpdateError::Signature)
    );
}

#[test]
fn unit_the_comment_is_one_line_and_ignores_the_case_of_the_hash() {
    let checksum = hashes_of(FILE).checksum;
    let lower = comment(&v("0.4.0"), ASSET, &checksum);
    assert_eq!(lower, comment(&v("0.4.0"), ASSET, &checksum.to_uppercase()));
    assert_eq!(
        lower,
        format!("orin-release-v2 version:0.4.0 file:{ASSET} blake3:{checksum}")
    );
    let (secret, _) = test_keys();
    let prehash = hashes_of(FILE).prehash;
    for split in ["two\nlines", "two\rlines"] {
        assert_eq!(
            sign(&secret, split, &prehash),
            Err(UpdateError::Parse("the trusted comment"))
        );
    }
}

#[test]
fn unit_text_that_is_not_a_prehashed_minisign_signature_is_named() {
    let (secret, public) = test_keys();
    let text = signed(&secret);
    let [untrusted, first, trusted, global] = lines(&text);
    // minisign's older mode signs the file itself; Orin never writes or reads it.
    let mut legacy = STANDARD.decode(&first).unwrap();
    legacy[..2].copy_from_slice(b"Ed");
    let legacy = STANDARD.encode(legacy);
    for bad in [
        String::new(),
        "not a signature\n".to_owned(),
        // Orin 0.3.0's format is not accepted by the updater.
        format!("{}\n", "ab".repeat(64)),
        format!("{untrusted}\n{first}\n{trusted}\n"),
        format!("{first}\n{trusted}\n{global}\n"),
        format!("{untrusted}\n{first}\n{}\n{global}\n", &trusted[9..]),
        format!("{untrusted}\n{legacy}\n{trusted}\n{global}\n"),
        format!("{untrusted}\n{}\n{trusted}\n{global}\n", &first[..96]),
        format!("{untrusted}\n{first}\n{trusted}\n{}\n", &global[..84]),
        format!("{untrusted}\n{first}\n{trusted}\nnot base64!\n"),
    ] {
        assert_eq!(
            accept(&[&public], &expected(), &bad),
            Err(UpdateError::Parse("the signature")),
            "{bad:?}"
        );
    }
    assert_eq!(
        accept(&["abc"], &expected(), &text),
        Err(UpdateError::Parse("the release key"))
    );
    assert_eq!(
        public_key("abc"),
        Err(UpdateError::Parse("the release key"))
    );
}
