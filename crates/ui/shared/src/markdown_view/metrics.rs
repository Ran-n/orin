// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 12:25:43.953196
//+ Revised: 	2026/11/18 00:33:58.658825
// -----------------------------------------------------------------------------

//! The sizes rendered Markdown is drawn with, for the file preview and for agent messages.

use crate::theme;
use orin_markdown::Block;

/// Heading levels Markdown has.
const HEADING_LEVELS: usize = 6;

/// The sizes one kind of rendered Markdown is drawn with, in pixels at the default text size.
#[derive(Debug, PartialEq)]
pub struct Metrics {
    /// Body text size and line height.
    pub(super) text: f32,
    pub(super) line: f32,
    /// A paragraph's margin above and below.
    pub(super) paragraph: f32,
    pub(super) code_padding: f32,
    pub(super) code_line: f32,
    /// Where list text starts.
    pub(super) list_indent: f32,
    /// Each heading level's size as a multiple of the body text, and its margin as a multiple
    /// of that size.
    headings: [(f32, f32); HEADING_LEVELS],
    /// Whether h1–h3 are drawn at normal weight with a rule under h1, as VS Code does.
    pub(super) document_headings: bool,
}

/// The file preview, as in VS Code: 14 px text on a 22 px line, a 1em paragraph margin, code
/// lines at 1.357em, the browser's 40 px list indent and its heading sizes.
pub const PREVIEW: Metrics = Metrics {
    text: 14.0,
    line: 22.0,
    paragraph: 14.0,
    code_padding: 16.0,
    code_line: 19.0,
    list_indent: 40.0,
    headings: [
        (2.0, 0.67),
        (1.5, 0.83),
        (1.17, 1.0),
        (1.0, 1.33),
        (0.83, 1.67),
        (0.67, 2.33),
    ],
    document_headings: true,
};

/// An agent's reply in a conversation: the interface text size, tighter spacing, and headings
/// that stay close to the body so a reply reads as a message rather than a document.
pub const MESSAGE: Metrics = Metrics {
    text: theme::TEXT_SIZE,
    line: 20.0,
    paragraph: 8.0,
    code_padding: 10.0,
    code_line: 18.0,
    list_indent: 22.0,
    headings: [
        (1.3, 0.6),
        (1.15, 0.65),
        (1.0, 0.75),
        (1.0, 0.75),
        (1.0, 0.75),
        (1.0, 0.75),
    ],
    document_headings: false,
};

impl Metrics {
    /// A heading's text size and margin in pixels at the base text size.
    pub(super) fn heading(&self, level: u8) -> (f32, f32) {
        let level = usize::from(level).clamp(1, HEADING_LEVELS);
        let (size, margin) = self.headings[level - 1];
        (self.text * size, self.text * size * margin)
    }

    /// A block's (top, bottom) margins in pixels at the base text size.
    pub(super) fn margins(&self, block: &Block) -> (f32, f32) {
        match block {
            Block::Heading(level, _) => {
                let (_, margin) = self.heading(*level);
                (margin, margin)
            }
            // A table has no margin of its own; its neighbours' margins separate it.
            Block::Table(_) => (0., 0.),
            // hr: 0.5em.
            Block::Rule => (self.text / 2., self.text / 2.),
            _ => (self.paragraph, self.paragraph),
        }
    }
}
