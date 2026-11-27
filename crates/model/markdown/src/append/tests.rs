// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/23 09:27:56.466912
//+ Revised: 	2026/11/25 19:50:53.575016
// -----------------------------------------------------------------------------

//! A reply parsed as it grows matches the same reply parsed whole, at every step.

use super::Parsed;
use crate::{Block, parse};
use proptest::prelude::*;

/// A reply with every kind of block an agent writes, including the ones whose meaning changes as
/// lines arrive: a setext heading, a table under its header, a fenced block with a blank line, a
/// loose list, a quote and a rule.
const REPLY: &str = "# Plan\n\nFirst **bold** step with `code` and [a link](src/main.rs).\n\
Second line of the same paragraph.\n\nUnderlined\n---\n\n| Column | Purpose |\n| --- | --- |\n\
| Code | Read |\n\n```rust\nfn main() {\n\n    println!(\"hi\");\n}\n```\n\n- one\n- two\n\n\
- three, loose\n\n1. first\n2. second\n\n> quoted\nlazy line\n\n***\n\nDone. ✓ é\n";

/// Grows `text` by `step` bytes at a time (on character boundaries), checking each step.
fn stream(text: &str, step: usize) {
    let mut shown = String::new();
    let mut parsed = Parsed::new("");
    let mut cut = 0;
    while cut < text.len() {
        cut = (cut + step).min(text.len());
        while !text.is_char_boundary(cut) {
            cut += 1;
        }
        let grown = &text[..cut];
        parsed = parsed.grown(&shown, grown);
        shown = grown.to_owned();
        assert_eq!(
            &*parsed.blocks,
            parse(grown).as_slice(),
            "after {cut} bytes:\n{grown}"
        );
    }
}

#[test]
fn unit_a_reply_streamed_a_byte_at_a_time_parses_as_a_whole() {
    stream(REPLY, 1);
}

#[test]
fn unit_a_reply_streamed_in_chunks_parses_as_a_whole() {
    for step in [3, 7, 16, 64] {
        stream(REPLY, step);
    }
}

#[test]
fn unit_text_that_did_not_only_grow_is_parsed_again_whole() {
    let before = Parsed::new("# One\n\nTwo");
    let edited = before.grown("# One\n\nTwo", "# Uno\n\nTwo");
    assert_eq!(&*edited.blocks, parse("# Uno\n\nTwo").as_slice());
}

#[test]
fn unit_blocks_before_the_last_two_are_kept() {
    let before = Parsed::new("# Title\n\nFirst paragraph.\n\nSecond");
    let after = before.grown(
        "# Title\n\nFirst paragraph.\n\nSecond",
        "# Title\n\nFirst paragraph.\n\nSecond, longer.",
    );
    assert_eq!(after.blocks.len(), 3);
    assert_eq!(before.blocks[..2], after.blocks[..2]);
}

#[test]
fn unit_a_change_before_the_last_blocks_is_parsed_again_whole() {
    let before = Parsed::new("# One\n\nTwo\n\nThree");
    let edited = before.grown("# One\n\nTwo\n\nThree", "# Uno\n\nTwo\n\nThree");
    assert_eq!(edited, Parsed::new("# Uno\n\nTwo\n\nThree"));
}

#[test]
fn unit_kept_blocks_are_reused_not_parsed_again() {
    let source = "# One\n\nTwo\n\nThree";
    let mut before = Parsed::new(source);
    before.blocks = [vec![Block::Rule], before.blocks[1..].to_vec()]
        .concat()
        .into();
    let after = before.grown(source, "# One\n\nTwo\n\nThree.");
    assert_eq!(after.blocks[0], Block::Rule);
}

#[test]
fn unit_every_block_starts_at_its_own_first_line() {
    let parsed = Parsed::new("a\n\n- b\n- c\n\n***\n\n    d\n\ne");
    assert_eq!(&*parsed.starts, [0, 3, 12, 17, 24]);
}

#[test]
fn regression_a_reply_with_bare_carriage_returns_repeats_no_block() {
    // Markdown ends a line at a lone `\r` as well, which wasn't looked for: every block seemed to
    // start at the first byte, and each chunk added all of them again.
    stream("a\r\rb\r\rc\r\rd", 1);
    assert_eq!(&*Parsed::new("a\r\rb\r\rc").starts, [0, 3, 6]);
}

proptest! {
    #[test]
    fn property_any_reply_grown_in_any_chunks_parses_as_a_whole(
        lines in proptest::collection::vec(
            prop_oneof![
                Just(String::new()),
                "[a-z ]{1,12}",
                "#{1,3} [a-z]{1,8}",
                "[-*] [a-z ]{1,8}",
                "[0-9]\\. [a-z]{1,8}",
                "> [a-z ]{1,8}",
                Just("```".to_owned()),
                Just("---".to_owned()),
                Just("===".to_owned()),
                Just("| a | b |".to_owned()),
                Just("| --- | --- |".to_owned()),
                "    [a-z]{1,8}",
            ],
            0..24,
        ),
        breaks in prop_oneof![Just("\n"), Just("\r\n"), Just("\r")],
        step in 1_usize..12,
    ) {
        stream(&lines.join(breaks), step);
    }
}
