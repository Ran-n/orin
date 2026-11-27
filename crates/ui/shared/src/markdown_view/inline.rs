// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 12:25:43.789592
//+ Revised: 	2026/11/24 11:25:47.876239
// -----------------------------------------------------------------------------

//! Draws a run of marked text, with links that can be clicked.
//!
//! Doesn't own: reaching the links with the keyboard (`links.rs`).

use super::{
    RenderContext,
    colors::{PreviewColors, preview_colors},
    links::{Link, LinkStop, LinkedText},
};
use gpui::{
    AnyElement, FontStyle, FontWeight, HighlightStyle, InteractiveText, SharedString,
    StrikethroughStyle, StyledText, div, prelude::*, px, rgb,
};
use orin_markdown::{Inline, Mark};

const STRIKE_THICKNESS: f32 = 1.0;

fn highlight(marks: &[Mark]) -> HighlightStyle {
    let colors = preview_colors();
    let mut style = HighlightStyle::default();
    for mark in marks {
        apply_mark(&mut style, mark, &colors);
    }
    style
}

/// Adds one mark's look to `style`.
fn apply_mark(style: &mut HighlightStyle, mark: &Mark, colors: &PreviewColors) {
    match mark {
        Mark::Strong => style.font_weight = Some(FontWeight::BOLD),
        Mark::Emphasis => style.font_style = Some(FontStyle::Italic),
        Mark::Strike => {
            style.strikethrough = Some(StrikethroughStyle {
                thickness: px(STRIKE_THICKNESS),
                color: None,
            });
        }
        Mark::Code => {
            style.background_color = Some(rgb(colors.inline_code_ground).into());
            style.color = Some(rgb(colors.inline_code).into());
        }
        // VS Code links are coloured, not underlined.
        Mark::Link(_) => style.color = Some(rgb(colors.link).into()),
    }
}

/// Each link's range in the text and where it leads.
fn links(inline: &Inline) -> Vec<Link> {
    inline
        .marks
        .iter()
        .filter_map(|(range, mark)| match mark {
            Mark::Link(index) => inline.links.get(*index).map(|url| Link {
                range: range.clone(),
                destination: url.clone(),
            }),
            _ => None,
        })
        .collect()
}

pub(super) fn render_inline(inline: &Inline, id: &str, context: &RenderContext) -> AnyElement {
    let segments = inline.segments();
    let source = SharedString::from(inline.text.clone());
    let text = StyledText::new(source.clone()).with_highlights(
        segments
            .iter()
            .map(|(range, marks)| (range.clone(), highlight(marks))),
    );
    let links = links(inline);
    if links.is_empty() {
        return text.into_any_element();
    }
    let drawn = LinkedText {
        text: source,
        layout: text.layout().clone(),
    };
    let stops = stops(&links, drawn, id, context);
    div()
        .relative()
        .child(clickable(text, links, id, context))
        .children(stops)
        .into_any_element()
}

/// A tab stop per link, in reading order.
fn stops(links: &[Link], text: LinkedText, id: &str, context: &RenderContext) -> Vec<LinkStop> {
    let shown = links.iter().filter(|link| !link.range.is_empty());
    shown
        .enumerate()
        .map(|(index, link)| LinkStop {
            id: format!("{id}-link-{index}"),
            link: link.clone(),
            text: text.clone(),
            links: context.links.clone(),
        })
        .collect()
}

/// Text whose links open their destinations when clicked.
fn clickable(
    text: StyledText,
    links: Vec<Link>,
    id: &str,
    context: &RenderContext,
) -> InteractiveText {
    let open = context.links.open.clone();
    let ranges = links.iter().map(|link| link.range.clone()).collect();
    InteractiveText::new(SharedString::from(id.to_owned()), text).on_click(
        ranges,
        move |index, window, cx| {
            if let Some(link) = links.get(index) {
                open(&link.destination, window, cx);
            }
        },
    )
}
