// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 12:25:44.161846
//+ Revised: 	2026/11/24 11:25:48.128169
// -----------------------------------------------------------------------------

//! Tests for the preview's sizes, colours and code-token cache.

use super::{
    Links, RenderContext,
    blocks::{Nesting, margins},
    colors::over,
    list::{bullet, item_gap},
    metrics::{MESSAGE, PREVIEW},
    tokens::{TOKEN_CACHE_BLOCKS, code_tokens},
};
use orin_markdown::{Block, Item, ListSpacing, parse};

#[test]
fn unit_colours_are_laid_over_their_ground() {
    assert_eq!(over(0x000000, 0xffffff, 0.), 0x000000);
    assert_eq!(over(0x000000, 0xffffff, 1.), 0xffffff);
    assert_eq!(over(0x000000, 0xffffff, 0.5), 0x808080);
    assert_eq!(over(0x282828, 0x0a0a0a, 0.4), 0x1c1c1c);
}

#[test]
fn unit_margins_follow_the_browser_defaults_vs_code_keeps() {
    assert_eq!(PREVIEW.heading(1), (28., 28. * 0.67));
    assert_eq!(PREVIEW.heading(2).0, 21.);
    assert_eq!(PREVIEW.margins(&Block::Rule), (7., 7.));
    assert_eq!(PREVIEW.margins(&Block::Table(Vec::new())), (0., 0.));
    assert_eq!(bullet(0), "•");
    assert_eq!(bullet(1), "◦");
    assert_eq!(bullet(5), "▪");
}

#[test]
fn unit_message_headings_stay_close_to_the_body_text() {
    for level in 1..=6 {
        let (size, margin) = MESSAGE.heading(level);
        assert!(
            size >= MESSAGE.text,
            "h{level} is never smaller than the body"
        );
        assert!(
            size <= MESSAGE.text * 1.3,
            "h{level} stays a message heading"
        );
        assert!(
            margin < PREVIEW.heading(level).1,
            "h{level} is spaced tighter"
        );
    }
    // Out-of-range levels are drawn as the nearest real one instead of panicking.
    assert_eq!(MESSAGE.heading(0), MESSAGE.heading(1));
    assert_eq!(MESSAGE.heading(9), MESSAGE.heading(6));
    assert!(MESSAGE.margins(&Block::Rule).0 < PREVIEW.margins(&Block::Rule).0);
}

/// The tokens of `code`, once the highlight thread has worked them out.
fn settled_tokens(code: &str) -> super::tokens::CodeTokens {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    loop {
        let tokens = code_tokens(Some("rust"), code);
        if !tokens.is_empty() {
            return tokens;
        }
        assert!(
            std::time::Instant::now() < deadline,
            "the block was never coloured"
        );
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
}

#[test]
fn unit_code_tokens_draw_plain_first_then_once_per_block() {
    let code = "fn main() {}\nlet first = 1;";
    assert!(
        code_tokens(Some("rust"), code).is_empty(),
        "a new block draws plain while it is coloured"
    );
    let first = settled_tokens(code);
    assert_eq!(first.len(), 2);
    assert!(!first[0].is_empty(), "Rust code is coloured");
    let again = code_tokens(Some("rust"), code);
    assert!(
        std::sync::Arc::ptr_eq(&first, &again),
        "the second frame reuses the tokens"
    );
    // The same text without a language, or in one no grammar knows, stays plain.
    assert!(code_tokens(None, code).is_empty());
    assert!(code_tokens(Some("no-such-language"), code).is_empty());
    // Filling the cache drops old blocks without losing correctness.
    for index in 0..=TOKEN_CACHE_BLOCKS {
        code_tokens(Some("rust"), &format!("let v{index} = {index};"));
    }
    assert_eq!(settled_tokens(code)[..], first[..]);
}

/// The items of the list `source` is, and the context they are drawn in.
fn list_of(source: &str) -> (Vec<Item>, RenderContext) {
    let Some(Block::List { items, .. }) = parse(source).into_iter().next() else {
        panic!("{source:?} is not a list");
    };
    let context = RenderContext {
        metrics: &PREVIEW,
        links: Links {
            open: std::rc::Rc::new(|_, _, _| {}),
            controls: Default::default(),
        },
        list_depth: 1,
        spacing: ListSpacing::of(&items),
    };
    (items, context)
}

#[test]
fn unit_only_a_loose_lists_paragraphs_have_margins() {
    let (tight, context) = list_of("- a\n- b\n");
    assert_eq!(
        margins(&tight[0].blocks[0], &context, Nesting::Nested),
        (0., 0.)
    );
    assert_eq!(item_gap(&tight[0], &tight[1], &context), 0.);
    let (loose, context) = list_of("- a\n\n  more\n\n- b\n  - c\n");
    let paragraph = (PREVIEW.paragraph, PREVIEW.paragraph);
    assert_eq!(
        margins(&loose[0].blocks[1], &context, Nesting::Nested),
        paragraph
    );
    assert_eq!(item_gap(&loose[0], &loose[1], &context), PREVIEW.paragraph);
    let nested = &loose[1].blocks[1];
    assert!(matches!(nested, Block::List { .. }));
    assert_eq!(margins(nested, &context, Nesting::Nested), (0., 0.));
}

#[test]
fn unit_tight_items_that_end_in_code_stay_next_to_each_other() {
    let (items, context) = list_of("- a\n  ```\n  code\n  ```\n- b\n");
    assert_eq!(item_gap(&items[0], &items[1], &context), 0.);
}
