// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 12:25:43.429185
//+ Revised: 	2026/11/25 19:50:53.463745
// -----------------------------------------------------------------------------

//! Walks the Markdown parser's events and routes each to the builder.

use super::{
    Block, Item, Mark, Task,
    builder::{Builder, Frame, InlineKind},
};
use pulldown_cmark::{Event, Options, Parser, Tag, TagEnd};

const OPTIONS: Options = Options::ENABLE_TABLES
    .union(Options::ENABLE_STRIKETHROUGH)
    .union(Options::ENABLE_TASKLISTS);

pub fn parse(source: &str) -> Vec<Block> {
    parse_with_starts(source).0
}

/// `source`'s blocks, with the byte where each top-level block starts: text appended to the
/// source can then be parsed again from its last block only (`append.rs`).
pub fn parse_with_starts(source: &str) -> (Vec<Block>, Vec<usize>) {
    let mut builder = Builder::new();
    let mut starts = Vec::new();
    let mut depth = 0_usize;
    let mut began = 0;
    for (event, range) in Parser::new_ext(source, OPTIONS).into_offset_iter() {
        if depth == 0 {
            // A top-level block owns its whole first line: an indented code block's range starts
            // after its indent, which parsed alone would read as a paragraph. A lone `\r` ends a
            // line in Markdown too.
            began = source[..range.start]
                .rfind(['\n', '\r'])
                .map_or(0, |line_break| line_break + 1);
        }
        match event {
            Event::Start(_) => depth += 1,
            Event::End(_) => depth = depth.saturating_sub(1),
            _ => {}
        }
        let before = builder.top_level_count();
        builder.event(event);
        let added = builder.top_level_count().saturating_sub(before);
        starts.extend(std::iter::repeat_n(began, added));
    }
    let blocks = builder.finish();
    // Text still open at the end is closed into a block by `finish`.
    starts.resize(blocks.len(), began);
    (blocks, starts)
}

impl Builder {
    fn event(&mut self, event: Event<'_>) {
        match event {
            Event::Start(tag) => self.start(tag),
            Event::End(tag) => self.end(tag),
            Event::Text(text) => self.text(&text),
            Event::Code(code) => self.inline_code(&code),
            Event::SoftBreak => self.text(" "),
            Event::HardBreak => self.text("\n"),
            Event::Rule => self.rule(),
            Event::TaskListMarker(true) => self.task_marker(Task::Done),
            Event::TaskListMarker(false) => self.task_marker(Task::Open),
            Event::FootnoteReference(name) => self.text(&format!("[{name}]")),
            Event::Html(_) | Event::InlineHtml(_) => {}
            Event::InlineMath(text) | Event::DisplayMath(text) => self.text(&text),
        }
    }

    fn start(&mut self, tag: Tag<'_>) {
        match tag {
            Tag::Paragraph => self.begin_inline(InlineKind::Paragraph),
            Tag::Heading { level, .. } => self.begin_inline(InlineKind::Heading(level as u8)),
            Tag::TableCell => self.begin_inline(InlineKind::Cell),
            Tag::BlockQuote(_) => self.begin_container(Frame::Quote(Vec::new())),
            Tag::List(start) => self.begin_container(Frame::List(start, Vec::new())),
            Tag::Table(_) => self.begin_container(Frame::Table(Vec::new(), Vec::new())),
            Tag::Item => self.begin_container(Frame::Item(Item::default())),
            Tag::CodeBlock(kind) => self.begin_code(kind),
            // An image shows its description, the closest a text preview can come.
            Tag::Emphasis | Tag::Image { .. } => self.open_mark(Mark::Emphasis),
            Tag::Strong => self.open_mark(Mark::Strong),
            Tag::Strikethrough => self.open_mark(Mark::Strike),
            Tag::Link { dest_url, .. } => self.open_link(dest_url.into_string()),
            _ => {}
        }
    }

    fn end(&mut self, tag: TagEnd) {
        match tag {
            TagEnd::Paragraph | TagEnd::Heading(_) | TagEnd::TableCell => self.finish_inline(),
            TagEnd::BlockQuote(_) => self.end_quote(),
            TagEnd::CodeBlock => self.end_code(),
            TagEnd::List(_) => self.end_list(),
            TagEnd::Item => self.end_item(),
            TagEnd::TableHead | TagEnd::TableRow => self.end_row(),
            TagEnd::Table => self.end_table(),
            TagEnd::Emphasis
            | TagEnd::Strong
            | TagEnd::Strikethrough
            | TagEnd::Image
            | TagEnd::Link => self.close_mark(),
            _ => {}
        }
    }

    fn inline_code(&mut self, code: &str) {
        self.open_mark(Mark::Code);
        self.text(code);
        self.close_mark();
    }

    fn rule(&mut self) {
        self.finish_inline();
        self.push_block(Block::Rule);
    }

    fn task_marker(&mut self, task: Task) {
        if let Some(Frame::Item(item)) = self.last_frame() {
            item.task = Some(task);
        }
    }

    fn end_row(&mut self) {
        if let Some(Frame::Table(rows, row)) = self.last_frame() {
            rows.push(std::mem::take(row));
        }
    }

    fn end_table(&mut self) {
        if let Some(Frame::Table(rows, _)) = self.pop_frame() {
            self.push_block(Block::Table(rows));
        }
    }

    fn end_quote(&mut self) {
        self.finish_inline();
        if let Some(Frame::Quote(blocks)) = self.pop_frame() {
            self.push_block(Block::Quote(blocks));
        }
    }

    fn end_list(&mut self) {
        self.finish_inline();
        if let Some(Frame::List(start, items)) = self.pop_frame() {
            self.push_block(Block::List { start, items });
        }
    }

    fn end_item(&mut self) {
        self.finish_inline();
        if let Some(Frame::Item(item)) = self.pop_frame()
            && let Some(Frame::List(_, items)) = self.last_frame()
        {
            items.push(item);
        }
    }
}
