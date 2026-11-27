// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 12:25:41.329778
//+ Revised: 	2026/11/25 19:51:07.279273
// -----------------------------------------------------------------------------

//! The first pass of a frame: shape the lines on screen and note where each one is drawn.

use super::{EditorLine, Geometry, Gutter, line::LineForm, runs::code_runs, wrapped::wrap_line};
use crate::{
    editor::{
        TextEditor, TextValue,
        highlight::{Highlight, LineTokens},
        motion,
    },
    long_line, theme,
};
use gpui::{Bounds, Context, Pixels, TextRun, Window, px};
use orin_editor::EditorBuffer;
use std::{borrow::Cow, ops::RangeInclusive, sync::Arc};

/// The narrowest a prompt's text is wrapped to, however small its box.
const MIN_WRAP_WIDTH: f32 = 40.0;

/// What this frame's size and scroll position let the editor draw.
struct Frame {
    /// A prompt wraps at the width of its box; a file scrolls sideways instead.
    wrap_width: Option<Pixels>,
    /// The last line on screen: highlighting stops there, and the rest is drawn later.
    shown: usize,
    /// The lines shaped this frame, so a long file costs the same as a short one. One extra
    /// row each side covers a partly visible line.
    visible: RangeInclusive<usize>,
}

/// A line of text as it is drawn, with the runs that colour it.
struct ColouredLine<'a> {
    text: Cow<'a, str>,
    runs: Vec<TextRun>,
}

impl Frame {
    fn new(gutter: Gutter, bounds: Bounds<Pixels>, window: &Window) -> Self {
        let geometry = Geometry::current(gutter);
        let row_at = |y: Pixels| ((f32::from(y) - geometry.top) / geometry.line).max(0.) as usize;
        let shown = row_at(window.viewport_size().height - bounds.top());
        let first = row_at(-bounds.top());
        let width = (bounds.size.width - px(2. * geometry.left)).max(px(MIN_WRAP_WIDTH));
        Self {
            wrap_width: (gutter == Gutter::Hidden).then_some(width),
            shown,
            visible: first.saturating_sub(1)..=shown.saturating_add(1),
        }
    }

    /// Whether line `index` is drawn this frame: every line of a prompt, whose rows size its box,
    /// and the lines on screen of a file.
    fn draws(&self, index: usize) -> bool {
        self.wrap_width.is_some() || self.visible.contains(&index)
    }

    /// What is drawn of `line`: all of it in a prompt, where it wraps, and as much of a file's as
    /// can be shaped for every key.
    fn drawn_text<'a>(&self, line: &'a str) -> Cow<'a, str> {
        if self.wrap_width.is_some() {
            Cow::Borrowed(line)
        } else {
            long_line::drawn(line)
        }
    }

    /// The drawn form of a line: wrapped for a prompt, shaped for a file.
    fn shape(&self, line: &ColouredLine, window: &mut Window) -> LineForm {
        let Some(width) = self.wrap_width else {
            let size = theme::scaled(theme::CODE_TEXT);
            let shaped = window.text_system().shape_line(
                line.text.clone().into_owned().into(),
                size,
                &line.runs,
                None,
            );
            return LineForm {
                shaped: Some(shaped),
                wrapped: None,
            };
        };
        LineForm {
            shaped: None,
            wrapped: wrap_line(&line.text, &line.runs, width, window),
        }
    }
}

pub(super) fn layout_lines(
    view: &mut TextEditor,
    bounds: Bounds<Pixels>,
    window: &mut Window,
    cx: &mut Context<TextEditor>,
) {
    let frame = Frame::new(view.gutter(), bounds, window);
    // The text is borrowed, and only the lines on screen are coloured and shaped, so a frame costs
    // a scan for line breaks however long the file is.
    let buffer = buffer_of(&view.value);
    let text = buffer.text();
    let tokens = tokens_on_screen(&mut view.highlighter, buffer, frame.shown, text);
    let mut lines = std::mem::take(&mut view.lines);
    shape_lines((text, tokens), &frame, &mut lines, window);
    view.bounds = Some(bounds);
    view.lines = lines;
    redraw_if_moved(view, cx);
}

/// The buffer behind `value`, borrowed apart from the editor's other fields.
fn buffer_of(value: &TextValue) -> &EditorBuffer {
    match value {
        TextValue::Document(document) => document.buffer(),
        TextValue::Prompt(buffer) => buffer,
    }
}

/// The colours of the lines on screen, from the highlight thread; none for a prompt.
fn tokens_on_screen<'a>(
    highlighter: &'a mut Option<Highlight>,
    buffer: &EditorBuffer,
    shown: usize,
    text: &str,
) -> &'a [LineTokens] {
    match highlighter.as_mut() {
        Some(highlight) => highlight.tokens(buffer.revision(), shown, || Arc::from(text)),
        None => &[],
    }
}

/// Put the lines of `text`, coloured by its tokens and shaped as `frame` draws them, into `lines`,
/// whose room the next frame uses again.
fn shape_lines(
    (text, tokens): (&str, &[LineTokens]),
    frame: &Frame,
    lines: &mut Vec<EditorLine>,
    window: &mut Window,
) {
    let font = window.text_style().font();
    lines.clear();
    for (index, (offset, line)) in motion::lines(text).enumerate() {
        let form = if frame.draws(index) {
            let line_tokens = tokens.get(index).map_or(&[][..], Vec::as_slice);
            let text = frame.drawn_text(line);
            let runs = code_runs(&text, line_tokens, &font);
            frame.shape(&ColouredLine { text, runs }, window)
        } else {
            LineForm::default()
        };
        let row = lines.last().map_or(0, EditorLine::next_row);
        lines.push(EditorLine::new(offset, line.len(), row, form));
    }
}

/// These are known only once the lines are laid out, and each asks for another frame.
fn redraw_if_moved(view: &mut TextEditor, cx: &mut Context<TextEditor>) {
    // Where the text opens, and then the caret's place: scroll to it when it is out of view.
    let opened = view.settle_opening();
    let scrolled = view.reveal_caret();
    // The box around a prompt is sized by its drawn rows: draw again when wrapping changed
    // how many there are.
    let rows = view.lines.last().map_or(0, EditorLine::next_row);
    let resized = view.visual_rows != rows;
    view.visual_rows = rows;
    // A file's canvas is sized by its widest line: draw again when one turned out wider.
    let shaped = view.lines.iter().filter_map(|line| line.shaped.as_ref());
    let widest = shaped.map(|line| line.width).max().unwrap_or_default();
    let widened = view.note_widest(widest);
    if opened || scrolled || resized || widened {
        draw_again(cx);
    }
}

/// Draw another frame after this one. GPUI doesn't start a frame for a change noted while it draws.
fn draw_again(cx: &mut Context<TextEditor>) {
    let editor = cx.entity_id();
    cx.defer(move |cx| cx.notify(editor));
}
