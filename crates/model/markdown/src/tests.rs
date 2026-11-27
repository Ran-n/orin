// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 12:25:43.499846
//+ Revised: 	2026/11/26 15:30:43.193348
// -----------------------------------------------------------------------------

//! Tests for the Markdown block model, link targets and the parse cache.

use super::*;
use std::path::PathBuf;

#[test]
fn unit_the_parse_cache_reuses_blocks_until_the_text_changes() {
    let cache = ParseCache::default();
    let first = cache.blocks("# Title");
    assert!(std::rc::Rc::ptr_eq(&first, &cache.blocks("# Title")));
    let changed = cache.blocks("# Other");
    assert!(!std::rc::Rc::ptr_eq(&first, &changed));
    assert_eq!(&*changed, parse("# Other").as_slice());
}

#[test]
fn regression_percent_escaped_links_open_the_named_file() {
    let current = Path::new("docs/guide.md");
    assert_eq!(
        link_target(current, "my%20notes.md"),
        LinkTarget::File(PathBuf::from("docs/my notes.md"))
    );
    assert_eq!(
        link_target(current, "caf%C3%A9.md#top"),
        LinkTarget::File(PathBuf::from("docs/caf\u{e9}.md"))
    );
    assert_eq!(link_target(current, "bad%2.md"), LinkTarget::Unopenable);
    assert_eq!(link_target(current, "bad%FF.md"), LinkTarget::Unopenable);
    // A sign isn't a hex digit, though the number parser takes one: this named a byte 0x01.
    assert_eq!(link_target(current, "a%+1.md"), LinkTarget::Unopenable);
    // An escaped parent step is still a parent step, and can't leave the project.
    assert_eq!(
        link_target(current, "%2E%2E/%2E%2E/secret"),
        LinkTarget::Outside
    );
}

fn paragraph(blocks: &[Block], index: usize) -> &Inline {
    match &blocks[index] {
        Block::Paragraph(inline) => inline,
        other => panic!("expected a paragraph, found {other:?}"),
    }
}

#[test]
fn unit_headings_paragraphs_and_rules() {
    let blocks = parse("# Title\n\nSome text\nwrapped.\n\n---\n\n### Small");
    assert_eq!(blocks.len(), 4);
    assert!(matches!(&blocks[0], Block::Heading(1, inline) if inline.text == "Title"));
    assert_eq!(paragraph(&blocks, 1).text, "Some text wrapped.");
    assert_eq!(blocks[2], Block::Rule);
    assert!(matches!(&blocks[3], Block::Heading(3, inline) if inline.text == "Small"));
}

#[test]
fn unit_inline_marks_cover_their_text() {
    let blocks = parse("A **bold** and *soft* `code` ~~gone~~ [site](https://example.com).");
    let inline = paragraph(&blocks, 0);
    assert_eq!(inline.text, "A bold and soft code gone site.");
    let marked = |mark: Mark| {
        inline
            .marks
            .iter()
            .find(|(_, candidate)| *candidate == mark)
            .map(|(range, _)| &inline.text[range.clone()])
    };
    assert_eq!(marked(Mark::Strong), Some("bold"));
    assert_eq!(marked(Mark::Emphasis), Some("soft"));
    assert_eq!(marked(Mark::Code), Some("code"));
    assert_eq!(marked(Mark::Strike), Some("gone"));
    assert_eq!(marked(Mark::Link(0)), Some("site"));
    assert_eq!(inline.links, ["https://example.com"]);
}

#[test]
fn unit_nested_marks_split_into_flat_segments() {
    let blocks = parse("**bold *both* bold**");
    let segments = paragraph(&blocks, 0).segments();
    assert_eq!(
        segments,
        vec![
            (0..5, vec![Mark::Strong]),
            (5..9, vec![Mark::Emphasis, Mark::Strong]),
            (9..14, vec![Mark::Strong]),
        ]
    );
}

#[test]
fn unit_tight_and_task_lists_keep_their_items() {
    let blocks = parse("- one\n- [x] done\n- [ ] todo\n  - nested\n\n3. three\n4. four");
    let Block::List { start: None, items } = &blocks[0] else {
        panic!("expected a bullet list: {blocks:?}");
    };
    assert_eq!(items.len(), 3);
    assert_eq!(items[0].task, None);
    assert_eq!(items[1].task, Some(Task::Done));
    assert_eq!(items[2].task, Some(Task::Open));
    assert_eq!(paragraph(&items[0].blocks, 0).text, "one");
    assert!(matches!(&items[2].blocks[1], Block::List { items, .. } if items.len() == 1));
    assert!(matches!(&blocks[1], Block::List { start: Some(3), items } if items.len() == 2));
}

#[test]
fn unit_code_blocks_quotes_and_tables() {
    let source =
        "```rust\nfn main() {}\n```\n\n> quoted **text**\n\n| A | B |\n| - | - |\n| 1 | 2 |\n";
    let blocks = parse(source);
    assert_eq!(
        blocks[0],
        Block::Code {
            language: Some("rust".into()),
            code: "fn main() {}".into()
        }
    );
    let Block::Quote(quoted) = &blocks[1] else {
        panic!("expected a quote: {blocks:?}");
    };
    assert_eq!(paragraph(quoted, 0).text, "quoted text");
    let Block::Table(rows) = &blocks[2] else {
        panic!("expected a table: {blocks:?}");
    };
    let texts: Vec<Vec<&str>> = rows
        .iter()
        .map(|row| row.iter().map(|cell| cell.text.as_str()).collect())
        .collect();
    assert_eq!(texts, vec![vec!["A", "B"], vec!["1", "2"]]);
}

#[test]
fn unit_html_is_left_out_and_images_show_their_description() {
    let blocks = parse("<div align=\"center\">\n\n![Orin logo](logo.png) text<br>\n\n</div>\n");
    assert_eq!(blocks.len(), 1);
    let inline = paragraph(&blocks, 0);
    assert_eq!(inline.text, "Orin logo text");
    assert_eq!(inline.marks, vec![(0..9, Mark::Emphasis)]);
}

#[test]
fn unit_plain_text_reads_every_block() {
    let blocks = parse("# Fixture\n\n- item\n\n| A |\n| - |\n| 1 |\n\n```\ncode\n```");
    assert_eq!(plain_text(&blocks), "Fixture\nitem\nA\n1\ncode");
    assert!(parse("").is_empty());
}

#[test]
fn regression_an_address_of_another_kind_is_unopenable() {
    let current = Path::new("docs/guide.md");
    // Said too, unlike an anchor.
    assert_eq!(
        link_target(current, "javascript:alert(1)"),
        LinkTarget::Unopenable
    );
    assert_eq!(
        link_target(current, "ftp://host/file"),
        LinkTarget::Unopenable
    );
    // Any other scheme too: these opened a tab for a file of that name, which doesn't exist.
    for address in [
        "tel:+15550100",
        "sms:+15550100",
        "data:text/plain,hi",
        "vbscript:x",
    ] {
        assert_eq!(
            link_target(current, address),
            LinkTarget::Unopenable,
            "{address}"
        );
    }
    // A drive letter isn't a scheme: one letter before the colon.
    assert_ne!(link_target(current, "C:/x.md"), LinkTarget::Unopenable);
}

#[test]
fn unit_links_resolve_inside_the_project_only() {
    let current = Path::new("docs/guide.md");
    assert_eq!(
        link_target(current, "https://example.com/x"),
        LinkTarget::External("https://example.com/x".into())
    );
    assert_eq!(
        link_target(current, "../README.md#install"),
        LinkTarget::File("README.md".into())
    );
    assert_eq!(
        link_target(current, "./api.md"),
        LinkTarget::File("docs/api.md".into())
    );
    assert_eq!(
        link_target(current, "/src/main.rs"),
        LinkTarget::File("src/main.rs".into())
    );
    assert_eq!(link_target(current, "#heading"), LinkTarget::None);
    // Said, unlike an anchor, so a press on it isn't met with nothing.
    assert_eq!(
        link_target(current, "../../outside.md"),
        LinkTarget::Outside
    );
}

#[test]
fn unit_markdown_extensions_are_recognised() {
    for name in ["README.md", "notes.MARKDOWN", "a.mdown", "b.mkd"] {
        assert!(is_markdown(Path::new(name)), "{name}");
    }
    for name in ["main.rs", "md", "README"] {
        assert!(!is_markdown(Path::new(name)), "{name}");
    }
}

/// `levels` nested containers around one word.
fn nested(marker: &str, levels: usize) -> String {
    format!("{}deep", marker.repeat(levels))
}

fn depth(blocks: &[Block]) -> usize {
    let inner = |block: &Block| match block {
        Block::Quote(blocks) => 1 + depth(blocks),
        Block::List { items, .. } => {
            1 + items
                .iter()
                .map(|item| depth(&item.blocks))
                .max()
                .unwrap_or_default()
        }
        _ => 0,
    };
    blocks.iter().map(inner).max().unwrap_or_default()
}

#[test]
fn regression_thousands_of_nested_containers_keep_their_text_and_a_bounded_depth() {
    // Drawing one call per level overflowed the stack and closed the app.
    for marker in ["> ", "- ", "> - "] {
        let blocks = parse(&nested(marker, 10_000));
        assert!(depth(&blocks) <= 32, "{marker}: {}", depth(&blocks));
        assert!(plain_text(&blocks).contains("deep"), "{marker}");
    }
}

#[test]
fn unit_text_after_containers_nested_too_deep_is_back_at_the_top() {
    let source = format!(
        "{}\n\n- [x] done\n\n| a | b |\n|-|-|\n| c | d |\n",
        nested("> ", 100)
    );
    let blocks = parse(&source);
    assert!(matches!(blocks[0], Block::Quote(_)));
    let Block::List { items, .. } = &blocks[1] else {
        panic!("{blocks:?}");
    };
    assert_eq!(items[0].task, Some(Task::Done));
    assert!(matches!(&blocks[2], Block::Table(rows) if rows.len() == 2));
}

#[test]
fn unit_a_table_nested_too_deep_keeps_its_cells_as_text() {
    let quote = "> ".repeat(40);
    let source = format!("{quote}| one | two |\n{quote}|-|-|\n{quote}| three | four |\n");
    let text = plain_text(&parse(&source));
    for cell in ["one", "two", "three", "four"] {
        assert!(text.contains(cell), "{text}");
    }
}

#[test]
fn unit_segments_list_the_marks_over_each_piece_in_order() {
    let inline = Inline {
        text: "abcdef".into(),
        marks: vec![
            (1..3, Mark::Code),
            (0..4, Mark::Strong),
            (4..4, Mark::Strike),
            (3..6, Mark::Emphasis),
        ],
        links: Vec::new(),
    };
    assert_eq!(
        inline.segments(),
        [
            (0..1, vec![Mark::Strong]),
            (1..3, vec![Mark::Code, Mark::Strong]),
            (3..4, vec![Mark::Strong, Mark::Emphasis]),
            (4..6, vec![Mark::Emphasis]),
        ]
    );
}

#[test]
fn regression_a_paragraph_of_thousands_of_marks_is_segmented_promptly() {
    // Each piece looked at every mark: 60,000 of them took minutes on the UI thread.
    let source = "`a` ".repeat(60_000);
    let blocks = parse(&source);
    let Block::Paragraph(inline) = &blocks[0] else {
        panic!("one paragraph");
    };
    let started = std::time::Instant::now();
    assert_eq!(inline.segments().len(), 60_000);
    assert!(started.elapsed() < std::time::Duration::from_secs(5));
}

#[test]
fn regression_thousands_of_nested_marks_keep_their_text_and_a_bounded_size() {
    // Each piece of text lists every mark over it: 10,000 nested ones took gigabytes to draw.
    let levels = 10_000;
    let source = format!("{}{}", "*a ".repeat(levels), "a* ".repeat(levels));
    let blocks = parse(&source);
    let Block::Paragraph(inline) = &blocks[0] else {
        panic!("one paragraph");
    };
    let segments = inline.segments();
    assert!(segments.iter().all(|(_, marks)| marks.len() <= 32));
    assert!(!segments.is_empty());
    let letters = plain_text(&blocks).matches('a').count();
    assert_eq!(letters, 2 * levels, "no text is lost");
}

#[test]
fn unit_marks_after_ones_nested_too_deep_are_back_on_their_own_text() {
    let source = format!("{}x{} **bold**", "*a ".repeat(40), " a*".repeat(40));
    let blocks = parse(&source);
    let Block::Paragraph(inline) = &blocks[0] else {
        panic!("one paragraph");
    };
    let (range, marks) = inline.segments().pop().expect("a bold piece");
    assert_eq!((&inline.text[range], marks), ("bold", vec![Mark::Strong]));
}

#[test]
fn unit_a_link_nested_too_deep_keeps_its_text_only() {
    let source = format!("{}[here](a.md){}", "*a ".repeat(40), " a*".repeat(40));
    let blocks = parse(&source);
    let Block::Paragraph(inline) = &blocks[0] else {
        panic!("one paragraph");
    };
    assert!(inline.text.contains("here") && inline.links.is_empty());
}

/// The spacing of the list that is the document's first block, and of each item.
fn spacing(source: &str) -> (ListSpacing, Vec<ListSpacing>) {
    let blocks = parse(source);
    let Block::List { items, .. } = &blocks[0] else {
        panic!("{blocks:?}");
    };
    let each = items.iter().map(|item| item.spacing).collect();
    (ListSpacing::of(items), each)
}

#[test]
fn unit_a_blank_line_between_items_makes_a_list_loose() {
    use ListSpacing::{Loose, Tight};
    assert_eq!(spacing("- a\n- b\n"), (Tight, vec![Tight, Tight]));
    assert_eq!(spacing("1. a\n\n2. b\n3. c\n"), (Loose, vec![Loose; 3]));
    assert_eq!(spacing("- [x] a\n\n- [ ] b\n"), (Loose, vec![Loose; 2]));
    assert_eq!(spacing("- a\n\n  more\n"), (Loose, vec![Loose]));
}

#[test]
fn unit_paragraphs_deeper_in_an_item_dont_make_its_list_loose() {
    use ListSpacing::{Loose, Tight};
    assert_eq!(spacing("- a\n  > quoted\n- b\n").0, Tight);
    let blocks = parse("- outer\n  - a\n\n  - b\n");
    let Block::List { items, .. } = &blocks[0] else {
        panic!("{blocks:?}");
    };
    assert_eq!(items[0].spacing, Tight);
    assert!(matches!(
        &items[0].blocks[1],
        Block::List { items, .. } if ListSpacing::of(items) == Loose
    ));
}

#[test]
fn unit_a_link_with_no_text_marks_nothing() {
    let blocks = parse("a [](b.md) c");
    assert!(paragraph(&blocks, 0).marks.is_empty());
}

#[test]
fn unit_a_task_nested_past_the_limit_does_not_tick_the_item_around_it() {
    let blocks = parse(&format!("{}[x] done", "- ".repeat(17)));
    assert!(!format!("{blocks:?}").contains("Done"));
}
