// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 12:25:43.198055
//+ Revised: 	2026/11/25 19:50:53.407666
// -----------------------------------------------------------------------------

//! Builds the block model while the parser walks the document.

use super::{Block, Inline, Item, ListSpacing, Mark};
use pulldown_cmark::CodeBlockKind;

/// How many containers may be open at once. Drawing a block descends one call per container, so a
/// document of nothing but `>` or `- ` would overflow the window's stack; what is nested deeper
/// keeps its text, shown in the deepest container that was opened.
const MAX_OPEN_CONTAINERS: usize = 32;
/// How many marks may be open at once in one run of text. Each piece of the text lists every mark
/// over it, so thousands of nested ones would take gigabytes to draw; text in deeper marks is kept
/// without them.
const MAX_OPEN_MARKS: usize = 32;

/// A container that is open while its children are parsed.
pub(super) enum Frame {
    Blocks(Vec<Block>),
    Quote(Vec<Block>),
    List(Option<u64>, Vec<Item>),
    Item(Item),
    /// The finished rows, and the row being filled.
    Table(Vec<Vec<Inline>>, Vec<Inline>),
}

pub(super) enum InlineKind {
    Paragraph,
    /// Text placed directly in a tight list item, without a paragraph around it.
    Bare,
    Heading(u8),
    Cell,
}

/// The inline run being built, with the marks opened in it but not yet closed.
struct OpenInline {
    kind: InlineKind,
    inline: Inline,
    open: Vec<(usize, Mark)>,
    /// Marks opened beyond the limit and not closed yet.
    refused: usize,
}

impl OpenInline {
    fn new(kind: InlineKind) -> Self {
        Self {
            kind,
            inline: Inline::default(),
            open: Vec::new(),
            refused: 0,
        }
    }

    /// Open a mark at the end of the text, unless too many are open already.
    fn open(&mut self, mark: Mark) {
        if self.open.len() >= MAX_OPEN_MARKS {
            self.refused += 1;
        } else {
            self.open.push((self.inline.text.len(), mark));
        }
    }

    fn open_link(&mut self, destination: String) {
        if self.open.len() >= MAX_OPEN_MARKS {
            self.refused += 1;
        } else {
            self.inline.links.push(destination);
            self.open(Mark::Link(self.inline.links.len() - 1));
        }
    }

    /// Close the mark opened last, which may be one beyond the limit. One over no text is dropped.
    fn close(&mut self) {
        if self.refused > 0 {
            self.refused -= 1;
            return;
        }
        let end = self.inline.text.len();
        if let Some((start, mark)) = self.open.pop()
            && start < end
        {
            self.inline.marks.push((start..end, mark));
        }
    }
}

pub(super) struct Builder {
    frames: Vec<Frame>,
    /// Containers begun beyond the limit and not ended yet; their blocks go to the last frame.
    refused: usize,
    inline: Option<OpenInline>,
    code: Option<(Option<String>, String)>,
}

impl Builder {
    pub(super) fn new() -> Self {
        Self {
            frames: vec![Frame::Blocks(Vec::new())],
            refused: 0,
            inline: None,
            code: None,
        }
    }

    /// The document's blocks, once every event has been applied.
    pub(super) fn finish(mut self) -> Vec<Block> {
        self.finish_inline();
        match self.frames.into_iter().next() {
            Some(Frame::Blocks(blocks)) => blocks,
            _ => Vec::new(),
        }
    }

    /// How many top-level blocks are finished so far.
    pub(super) fn top_level_count(&self) -> usize {
        match self.frames.first() {
            Some(Frame::Blocks(blocks)) => blocks.len(),
            _ => 0,
        }
    }

    pub(super) fn push_block(&mut self, block: Block) {
        match self.frames.last_mut() {
            Some(Frame::Blocks(blocks) | Frame::Quote(blocks)) => blocks.push(block),
            Some(Frame::Item(item)) => item.blocks.push(block),
            Some(Frame::List(..) | Frame::Table(..)) | None => {
                tracing::debug!(target: "orin::markdown", "block outside a container was dropped");
            }
        }
    }

    pub(super) fn begin_inline(&mut self, kind: InlineKind) {
        self.finish_inline();
        self.inline = Some(OpenInline::new(kind));
    }

    fn inline(&mut self) -> &mut OpenInline {
        self.inline
            .get_or_insert_with(|| OpenInline::new(InlineKind::Bare))
    }

    pub(super) fn finish_inline(&mut self) {
        let Some(OpenInline { kind, inline, .. }) = self.inline.take() else {
            return;
        };
        match kind {
            InlineKind::Paragraph => {
                self.loosen_item();
                self.push_block(Block::Paragraph(inline));
            }
            InlineKind::Bare => self.push_block(Block::Paragraph(inline)),
            InlineKind::Heading(level) => self.push_block(Block::Heading(level, inline)),
            InlineKind::Cell => {
                if let Some(Frame::Table(_, row)) = self.frames.last_mut() {
                    row.push(inline);
                } else if !inline.text.is_empty() {
                    // The table was nested too deep to be one: its cells keep their text.
                    self.push_block(Block::Paragraph(inline));
                }
            }
        }
    }

    /// A paragraph right inside an item is how a loose list's items are parsed.
    fn loosen_item(&mut self) {
        if let Some(Frame::Item(item)) = self.last_frame() {
            item.spacing = ListSpacing::Loose;
        }
    }

    pub(super) fn text(&mut self, text: &str) {
        if let Some((_, code)) = &mut self.code {
            code.push_str(text);
        } else {
            self.inline().inline.text.push_str(text);
        }
    }

    pub(super) fn open_mark(&mut self, mark: Mark) {
        self.inline().open(mark);
    }

    pub(super) fn open_link(&mut self, destination: String) {
        self.inline().open_link(destination);
    }

    pub(super) fn close_mark(&mut self) {
        self.inline().close();
    }

    /// Open a container, which ends the text before it.
    pub(super) fn begin_container(&mut self, frame: Frame) {
        self.finish_inline();
        // An item always goes with its list: a list without one would have nowhere to put text.
        let full = !matches!(frame, Frame::Item(_)) && self.frames.len() >= MAX_OPEN_CONTAINERS;
        if full || self.refused > 0 {
            self.refused += 1;
            return;
        }
        self.frames.push(frame);
    }

    /// Close the container opened last; `None` when that was one beyond the limit.
    pub(super) fn pop_frame(&mut self) -> Option<Frame> {
        if self.refused > 0 {
            self.refused -= 1;
            return None;
        }
        self.frames.pop()
    }

    /// The container opened last, unless it was one beyond the limit.
    pub(super) fn last_frame(&mut self) -> Option<&mut Frame> {
        if self.refused > 0 {
            return None;
        }
        self.frames.last_mut()
    }

    pub(super) fn begin_code(&mut self, kind: CodeBlockKind<'_>) {
        self.finish_inline();
        let language = match kind {
            CodeBlockKind::Fenced(info) => info.split_whitespace().next().map(str::to_owned),
            CodeBlockKind::Indented => None,
        };
        self.code = Some((language, String::new()));
    }

    pub(super) fn end_code(&mut self) {
        if let Some((language, code)) = self.code.take() {
            self.push_block(Block::Code {
                language,
                code: code.trim_end_matches('\n').to_owned(),
            });
        }
    }
}
