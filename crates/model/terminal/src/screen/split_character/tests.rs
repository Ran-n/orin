// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 17:55:04.838812
//+ Revised: 	2026/11/24 07:48:02.206260
// -----------------------------------------------------------------------------

//! Where a read may cut a character, and what is held back until the rest arrives.

use super::*;

#[test]
fn unit_a_cut_off_character_is_the_incomplete_tail() {
    assert_eq!(
        incomplete_tail(b"ab\xc4"),
        1,
        "lead byte of a 2-byte character"
    );
    assert_eq!(incomplete_tail(b"ab\xe2\x9c"), 2, "2 of a 3-byte character");
    assert_eq!(
        incomplete_tail(b"\xf0\x9f\x98"),
        3,
        "3 of a 4-byte character"
    );
}

#[test]
fn unit_complete_ascii_and_invalid_tails_are_not_held() {
    for bytes in [
        &b""[..],
        b"abc",
        "é".as_bytes(),
        "✓".as_bytes(),
        b"a\xa5",
        b"a\xff",
        b"\xe0\x80",
        b"\x9c\x98\x80",
    ] {
        assert_eq!(incomplete_tail(bytes), 0, "{bytes:?}");
    }
}

#[test]
fn unit_a_held_character_is_parsed_with_the_next_read() {
    let mut split = SplitCharacter::default();
    assert_eq!(&*split.complete(b"ab\xc4"), b"ab");
    assert_eq!(&*split.complete(b"\xaf!\xa5"), b"\xc4\xaf!\xa5");
    assert_eq!(
        &*split.complete(b"cd"),
        b"cd",
        "nothing is held after a complete read"
    );
}

#[test]
fn unit_a_character_cut_across_three_reads_is_joined() {
    let mut split = SplitCharacter::default();
    assert_eq!(&*split.complete(b"\xf0"), b"");
    assert_eq!(&*split.complete(b"\x9f\x98"), b"");
    assert_eq!(&*split.complete(b"\x80x"), "😀x".as_bytes());
}
