// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 12:25:43.568325
//+ Revised: 	2026/11/25 19:51:07.833364
// -----------------------------------------------------------------------------

//! Draws a run of blocks with collapsing margins, and each kind of block.

use super::{
    RenderContext, code::code_lines, colors::preview_colors, inline::render_inline, list::list,
    metrics::Metrics, table::table,
};
use crate::theme;
use gpui::{AnyElement, Div, FontWeight, SharedString, div, prelude::*, relative, rgb};
use orin_markdown::{Block, Inline, ListSpacing};

const CODE_RADIUS: f32 = 3.0;
/// Quote: `margin: 0 7px 0 5px; padding: 0 16px 0 10px`, and a 5 px bar on the left.
const QUOTE_MARGIN_LEFT: f32 = 5.0;
const QUOTE_MARGIN_RIGHT: f32 = 7.0;
const QUOTE_PADDING_LEFT: f32 = 10.0;
const QUOTE_PADDING_RIGHT: f32 = 16.0;
const QUOTE_BAR: f32 = 5.0;
/// hr: a 2 px rule.
const RULE_HEIGHT: f32 = 2.0;
const H1_LINE_HEIGHT: f32 = 1.2;
const HEADING_LINE_HEIGHT: f32 = 1.25;
/// The space between an h1 and the rule under it, as a multiple of its size.
const H1_RULE_GAP: f32 = 0.3;
/// The deepest heading level VS Code draws at normal weight.
const LAST_LIGHT_HEADING: u8 = 3;

/// Where a run of blocks sits: the outermost run keeps its first top and last bottom margin; a
/// nested one (inside a quote or list item) lets them collapse out of its container, as CSS
/// margins do.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Nesting {
    Outermost,
    Nested,
}

/// A run of sibling blocks: the blocks, the id their element ids grow from, and where the run sits.
#[derive(Clone, Copy)]
pub(super) struct BlockRun<'a> {
    pub blocks: &'a [Block],
    pub id: &'a str,
    pub nesting: Nesting,
}

/// The space a block keeps above it, and below it when it closes the outermost run.
struct Spacing {
    above: f32,
    below: Option<f32>,
}

pub(super) fn render_blocks(
    blocks: &[Block],
    id: &str,
    context: &RenderContext,
    nesting: Nesting,
) -> Vec<AnyElement> {
    let run = BlockRun {
        blocks,
        id,
        nesting,
    };
    (0..blocks.len())
        .map(|index| render_block_at(run, index, context))
        .collect()
}

/// Block `index` of the run, with the space its neighbours leave around it; drawing
/// one block alone gives the same result as drawing the whole run, so a list can draw only the
/// blocks on screen.
pub(super) fn render_block_at(run: BlockRun, index: usize, context: &RenderContext) -> AnyElement {
    let BlockRun {
        blocks,
        id,
        nesting,
    } = run;
    let block = &blocks[index];
    let (top, bottom) = margins(block, context, nesting);
    let previous_bottom = index
        .checked_sub(1)
        .map(|previous| margins(&blocks[previous], context, nesting).1);
    let spacing = Spacing {
        above: collapsed_margin(previous_bottom, top, nesting),
        below: (index + 1 == blocks.len() && nesting == Nesting::Outermost).then_some(bottom),
    };
    block_row(block, &format!("{id}.{index}"), context, spacing)
}

/// One block with the space around it.
fn block_row(block: &Block, id: &str, context: &RenderContext, spacing: Spacing) -> AnyElement {
    div()
        .mt(theme::scaled(spacing.above))
        .when_some(spacing.below, |element, bottom| {
            element.mb(theme::scaled(bottom))
        })
        .child(render_block(block, id, context))
        .into_any_element()
}

/// A nested list has no margins of its own, and neither has the text of a tight list's items.
pub(super) fn margins(block: &Block, context: &RenderContext, nesting: Nesting) -> (f32, f32) {
    let in_list = context.list_depth > 0 && nesting == Nesting::Nested;
    let tight = context.spacing == ListSpacing::Tight;
    match block {
        Block::List { .. } if in_list => (0., 0.),
        Block::Paragraph(_) if in_list && tight => (0., 0.),
        _ => context.metrics.margins(block),
    }
}

/// Adjoining margins collapse into the larger of the two.
fn collapsed_margin(previous_bottom: Option<f32>, top: f32, nesting: Nesting) -> f32 {
    match (previous_bottom, nesting) {
        (Some(previous), _) => f32::max(previous, top),
        (None, Nesting::Outermost) => top,
        (None, Nesting::Nested) => 0.,
    }
}

fn render_block(block: &Block, id: &str, context: &RenderContext) -> AnyElement {
    match block {
        Block::Heading(level, inline) => heading(*level, inline, id, context),
        Block::Paragraph(inline) => div()
            .child(render_inline(inline, id, context))
            .into_any_element(),
        Block::Code { language, code } => {
            code_block(language.as_deref(), code, id, context.metrics)
        }
        Block::Quote(blocks) => quote(blocks, id, context),
        Block::List { start, items } => list(*start, items, id, context),
        Block::Table(rows) => table(rows, id, context),
        Block::Rule => rule(),
    }
}

fn heading(level: u8, inline: &Inline, id: &str, context: &RenderContext) -> AnyElement {
    let (size, _) = context.metrics.heading(level);
    let document = context.metrics.document_headings;
    let line_height = if level == 1 {
        H1_LINE_HEIGHT
    } else {
        HEADING_LINE_HEIGHT
    };
    div()
        .text_size(theme::scaled(size))
        .line_height(relative(line_height))
        // VS Code draws h1–h3 at normal weight; h4–h6 keep the browser's bold. In a
        // message every heading is bold, since its size barely differs from the body.
        .when(level > LAST_LIGHT_HEADING || !document, |heading| {
            heading.font_weight(FontWeight::BOLD)
        })
        .when(level == 1 && document, |heading| ruled(heading, size))
        .child(render_inline(inline, id, context))
        .into_any_element()
}

/// The space and rule under a document's h1, which is sized by its own text.
fn ruled(heading: Div, size: f32) -> Div {
    heading
        .pb(theme::scaled(size * H1_RULE_GAP))
        .border_b_1()
        .border_color(rgb(preview_colors().rule))
}

fn code_block(language: Option<&str>, code: &str, id: &str, metrics: &Metrics) -> AnyElement {
    let mut block = div()
        .id(SharedString::from(format!("{id}-code")))
        // Each line as wide as its text: how far the block scrolls sideways.
        .flex()
        .flex_col()
        .items_start()
        .overflow_x_scroll()
        .p(theme::scaled(metrics.code_padding))
        .rounded(theme::scaled(CODE_RADIUS))
        .bg(rgb(preview_colors().code_block))
        .font_family(theme::code_font())
        .text_size(theme::scaled(metrics.text))
        .line_height(theme::scaled(metrics.code_line))
        .children(code_lines(language, code, metrics.code_line));
    // A wheel turned up or down scrolls the page past the block, never the block sideways.
    block.style().restrict_scroll_to_axis = Some(true);
    block.into_any_element()
}

fn quote(blocks: &[Block], id: &str, context: &RenderContext) -> AnyElement {
    let colors = preview_colors();
    theme::column()
        .ml(theme::scaled(QUOTE_MARGIN_LEFT))
        .mr(theme::scaled(QUOTE_MARGIN_RIGHT))
        .pl(theme::scaled(QUOTE_PADDING_LEFT))
        .pr(theme::scaled(QUOTE_PADDING_RIGHT))
        .border_l(theme::scaled(QUOTE_BAR))
        .border_color(rgb(colors.quote_bar))
        .bg(rgb(colors.quote_ground))
        .children(render_blocks(blocks, id, context, Nesting::Nested))
        .into_any_element()
}

fn rule() -> AnyElement {
    div()
        .h(theme::scaled(RULE_HEIGHT))
        .w_full()
        .bg(rgb(preview_colors().rule))
        .into_any_element()
}
