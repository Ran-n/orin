// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/12 08:39:25.563142
//+ Revised: 	2026/11/24 07:47:50.033924
// -----------------------------------------------------------------------------

//! Markdown parsed into a small block model for the Code column's preview.
//!
//! The model is free of GPUI so it can be tested on its own; `markdown_view` draws it.
//! Raw HTML is left out of the preview, as it can't be shown faithfully without a browser engine.

mod append;
mod builder;
mod links;
mod parse;
#[cfg(test)]
mod tests;

pub use append::Parsed;
pub use links::{LinkTarget, link_target};
pub use parse::parse;

use std::{
    cell::RefCell,
    collections::BTreeSet,
    hash::{DefaultHasher, Hash, Hasher},
    ops::Range,
    path::Path,
    rc::Rc,
};

/// The file extensions the preview understands.
const EXTENSIONS: [&str; 4] = ["md", "markdown", "mdown", "mkd"];

/// Inline styling over a byte range of an [`Inline`]'s text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mark {
    Strong,
    Emphasis,
    Code,
    Strike,
    /// Index into [`Inline::links`].
    Link(usize),
}

/// One run of text with its marks, such as a paragraph, heading, or table cell.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Inline {
    pub text: String,
    pub marks: Vec<(Range<usize>, Mark)>,
    pub links: Vec<String>,
}

impl Inline {
    /// Split the text where any mark starts or ends, so each piece has one set of marks, in the
    /// order they are listed.
    pub fn segments(&self) -> Vec<(Range<usize>, Vec<Mark>)> {
        let edges = self.mark_edges();
        let mut open = BTreeSet::new();
        let mut segments = Vec::new();
        for (index, &(at, mark, edge)) in edges.iter().enumerate() {
            match edge {
                Edge::End => open.remove(&mark),
                Edge::Start => open.insert(mark),
            };
            let next = edges.get(index + 1).map_or(at, |&(next, ..)| next);
            if next > at && !open.is_empty() {
                let marks = open.iter().map(|&mark| self.marks[mark].1).collect();
                segments.push((at..next, marks));
            }
        }
        segments
    }

    /// Where each mark (by its index) starts and ends, in text order.
    fn mark_edges(&self) -> Vec<(usize, usize, Edge)> {
        let covering = self.marks.iter().enumerate();
        let mut edges: Vec<_> = covering
            .filter(|(_, (range, _))| !range.is_empty())
            .flat_map(|(mark, (range, _))| {
                [
                    (range.start, mark, Edge::Start),
                    (range.end, mark, Edge::End),
                ]
            })
            .collect();
        edges.sort_unstable_by_key(|&(at, mark, _)| (at, mark));
        edges
    }
}

/// Which end of a mark is at an offset of the text.
#[derive(Clone, Copy)]
enum Edge {
    Start,
    End,
}

/// A task-list item's box.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Task {
    /// `- [x]`: ticked.
    Done,
    /// `- [ ]`: not ticked yet.
    Open,
}

/// How a list's items are written: a blank line anywhere between them makes the list loose, and
/// each item's text a paragraph.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ListSpacing {
    #[default]
    Tight,
    Loose,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Item {
    /// `Some` for a task-list item, telling whether it is ticked.
    pub task: Option<Task>,
    /// Whether its text is in paragraphs; an item without text of its own is tight in any list.
    pub spacing: ListSpacing,
    pub blocks: Vec<Block>,
}

impl ListSpacing {
    /// The spacing of a whole list: one loose item makes it loose.
    pub fn of(items: &[Item]) -> Self {
        if items.iter().any(|item| item.spacing == Self::Loose) {
            Self::Loose
        } else {
            Self::Tight
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Block {
    Heading(u8, Inline),
    Paragraph(Inline),
    /// A code block; `language` is the first word of a fence's info string, if any.
    Code {
        language: Option<String>,
        code: String,
    },
    Quote(Vec<Block>),
    /// `start` is the first number of an ordered list, `None` for bullets.
    List {
        start: Option<u64>,
        items: Vec<Item>,
    },
    /// The first row is the header.
    Table(Vec<Vec<Inline>>),
    Rule,
}

/// The readable text of the blocks, one block per line; used by the UI test driver.
pub fn plain_text(blocks: &[Block]) -> String {
    let mut lines = Vec::new();
    collect_text(blocks, &mut lines);
    lines.join("\n")
}

fn collect_text(blocks: &[Block], lines: &mut Vec<String>) {
    for block in blocks {
        match block {
            Block::Heading(_, inline) | Block::Paragraph(inline) => lines.push(inline.text.clone()),
            Block::Code { code, .. } => lines.push(code.clone()),
            Block::Quote(blocks) => collect_text(blocks, lines),
            Block::List { items, .. } => items
                .iter()
                .for_each(|item| collect_text(&item.blocks, lines)),
            Block::Table(rows) => lines.extend(rows.iter().map(|row| row_text(row))),
            Block::Rule => {}
        }
    }
}

fn row_text(row: &[Inline]) -> String {
    let cells: Vec<&str> = row.iter().map(|cell| cell.text.as_str()).collect();
    cells.join(" | ")
}

/// The last parsed source and its blocks. The preview repaints on every frame (a blinking caret,
/// a scroll), and parsing a long file each time is the costliest part of drawing it.
#[derive(Default)]
pub struct ParseCache {
    last: RefCell<Option<(u64, Rc<[Block]>)>>,
}

impl ParseCache {
    /// The blocks of `source`, parsed again only when the text changed.
    pub fn blocks(&self, source: &str) -> Rc<[Block]> {
        let mut hasher = DefaultHasher::new();
        source.hash(&mut hasher);
        let key = hasher.finish();
        let mut last = self.last.borrow_mut();
        if let Some((cached, blocks)) = last.as_ref()
            && *cached == key
        {
            return blocks.clone();
        }
        let blocks: Rc<[Block]> = parse(source).into();
        *last = Some((key, blocks.clone()));
        blocks
    }
}

/// True for the file extensions the preview understands.
pub fn is_markdown(path: &Path) -> bool {
    path.extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| {
            EXTENSIONS
                .iter()
                .any(|known| extension.eq_ignore_ascii_case(known))
        })
}
