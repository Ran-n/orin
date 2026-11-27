// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 12:38:11.620182
//+ Revised: 	2026/11/25 19:51:06.059412
// -----------------------------------------------------------------------------

//! A diff drawn as a virtual list: the lines are split once when the diff arrives, and only the
//! rows on screen are built each frame, so a diff of any size scrolls like a short one. Views
//! that show a diff (the Code view today) keep one `DiffList` and hand it each new text.

use super::numbers::Hunk;
use crate::{
    controls::{Extent, Scroll, moved},
    drawn_scale::DrawnScale,
    long_line, theme,
};
use gpui::{
    Div, ListHorizontalSizingBehavior, UniformList, UniformListScrollHandle, div, point,
    prelude::*, px, rgb, uniform_list,
};
use std::{ops::Range, rc::Rc};

/// A row's height at the default text size; it grows with the text.
const DIFF_LINE_HEIGHT: f32 = 19.0;
/// A digit's width in the code font at the diff's size, and the room around a gutter's number.
const DIGIT_WIDTH: f32 = 8.0;
const GUTTER_PADDING: f32 = 14.0;

/// What a diff line is, which decides its colours.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LineKind {
    /// `+++` or `---`: the names of the compared files.
    FileHeader,
    Added,
    Removed,
    /// `@@`: where a hunk starts.
    Hunk,
    /// `\ No newline at end of file`: about the line above, and no line of either file.
    Note,
    Context,
}

impl LineKind {
    /// What `line` is outside a hunk; within one, [`Hunk::line`] knows better.
    pub fn of(line: &str) -> Self {
        if line.starts_with("+++") || line.starts_with("---") {
            Self::FileHeader
        } else if line.starts_with('+') {
            Self::Added
        } else if line.starts_with('-') {
            Self::Removed
        } else if line.starts_with("@@") {
            Self::Hunk
        } else if line.starts_with("\\ ") {
            Self::Note
        } else {
            Self::Context
        }
    }

    /// The line's text colour and, for added and removed lines, its ground.
    fn colors(self) -> (u32, Option<u32>) {
        let colors = theme::colors();
        match self {
            Self::FileHeader | Self::Note => (colors.muted, None),
            Self::Added => (colors.accent, Some(colors.added_surface)),
            Self::Removed => (colors.error, Some(colors.removed_surface)),
            Self::Hunk => (colors.walnut, None),
            Self::Context => (colors.soft_text, None),
        }
    }
}

/// One line of the diff: where it sits in the text, and its kind.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiffLine {
    pub range: Range<usize>,
    pub kind: LineKind,
    /// The line's number in the old file and in the new one, where it has one.
    pub old: Option<u32>,
    pub new: Option<u32>,
}

/// The lines of the diff `text`, as `str::lines` splits them (without `\n` or `\r\n`).
pub fn split_lines(text: &str) -> Vec<DiffLine> {
    let mut hunk: Option<Hunk> = None;
    let mut lines = plain_lines(text);
    for line in &mut lines {
        let source = &text[line.range.clone()];
        let within = hunk.as_mut().and_then(|hunk| hunk.line(source));
        (line.kind, (line.old, line.new)) =
            within.unwrap_or_else(|| (LineKind::of(source), (None, None)));
        if line.kind == LineKind::Hunk {
            hunk = Hunk::starting(source);
        }
    }
    lines
}

/// The lines of `text` as they are: none added or removed, and none numbered.
fn plain_lines(text: &str) -> Vec<DiffLine> {
    let mut lines = Vec::new();
    let mut start = 0;
    for line in text.lines() {
        let range = start..start + line.len();
        start = text[range.end..]
            .find('\n')
            .map_or(text.len(), |newline| range.end + newline + 1);
        lines.push(DiffLine {
            kind: LineKind::Context,
            range,
            old: None,
            new: None,
        });
    }
    lines
}

pub struct DiffList {
    text: Rc<str>,
    lines: Rc<[DiffLine]>,
    /// The widest line, which sets how far the list scrolls sideways.
    longest: usize,
    /// How many digits the widest line number has, which sets the gutters' width.
    digits: usize,
    scroll: UniformListScrollHandle,
    /// The text size it was last drawn at, which the scrolling belongs to.
    pub(super) drawn_scale: DrawnScale,
}

impl Default for DiffList {
    fn default() -> Self {
        Self {
            text: "".into(),
            lines: Rc::new([]),
            longest: 0,
            digits: 0,
            scroll: UniformListScrollHandle::new(),
            drawn_scale: DrawnScale::default(),
        }
    }
}

impl DiffList {
    /// Show `text`, keeping the scroll position (a refresh of the same diff stays in place).
    pub fn show(&mut self, text: Rc<str>) {
        let lines = split_lines(&text);
        self.show_lines(text, lines);
    }

    /// Show `text` that is no diff (a new file, a note), so a line of it that starts with `+` or
    /// `-` isn't drawn as added or removed.
    pub fn show_plain(&mut self, text: Rc<str>) {
        let lines = plain_lines(&text);
        self.show_lines(text, lines);
    }

    fn show_lines(&mut self, text: Rc<str>, lines: Vec<DiffLine>) {
        self.longest = lines
            .iter()
            .enumerate()
            .max_by_key(|(index, line)| {
                let columns = long_line::drawn_columns(&text[line.range.clone()]);
                (columns, usize::MAX - index)
            })
            .map_or(0, |(index, _)| index);
        let widest = lines.iter().flat_map(|line| line.old.max(line.new)).max();
        self.digits = widest.map_or(0, |number| number.to_string().len());
        self.lines = lines.into();
        self.text = text;
    }

    /// Start at the top again: another file, or the other of staged and unstaged.
    pub fn reset_scroll(&mut self) {
        self.scroll = UniformListScrollHandle::new();
    }

    /// How far down the list is scrolled and how far it can go, in pixels, and its line count.
    pub fn scroll_position(&self) -> (f32, f32, usize) {
        let state = self.scroll.0.borrow();
        let handle = &state.base_handle;
        let down = -f32::from(handle.offset().y);
        (
            down,
            f32::from(handle.max_offset().height),
            self.lines.len(),
        )
    }

    #[cfg(any(test, feature = "test-support"))]
    pub fn lines(&self) -> &[DiffLine] {
        &self.lines
    }

    /// Scroll by a key: a line or a page of the rows, or to either end.
    pub fn scroll(&self, step: Scroll) {
        let (down, max, _) = self.scroll_position();
        let viewport = self.scroll.0.borrow().base_handle.bounds();
        let page = f32::from(viewport.size.height);
        let line = theme::metric(DIFF_LINE_HEIGHT);
        self.scroll_to(moved(step, down, Extent { line, page, max }));
    }

    /// Scroll to `down` pixels from the top.
    pub(super) fn scroll_to(&self, down: f32) {
        let state = self.scroll.0.borrow();
        let handle = &state.base_handle;
        handle.set_offset(point(handle.offset().x, px(-down)));
    }

    /// The rows of the diff in a list with the id `id`, scrolling both ways.
    pub fn render(&self, id: &'static str) -> UniformList {
        self.drawn_scale
            .keep_place(&self.scroll.0.borrow().base_handle);
        let (text, lines, digits) = (self.text.clone(), self.lines.clone(), self.digits);
        uniform_list(id, lines.len(), move |range, _, _| {
            lines[range]
                .iter()
                .map(|line| diff_row(&text[line.range.clone()], line, digits))
                .collect::<Vec<_>>()
        })
        .track_scroll(self.scroll.clone())
        .with_width_from_item(Some(self.longest))
        .with_horizontal_sizing_behavior(ListHorizontalSizingBehavior::Unconstrained)
    }
}

/// One row: the old and new numbers in two gutters (none in a diff without hunks), then the line
/// on its ground across the whole row.
fn diff_row(text: &str, line: &DiffLine, digits: usize) -> Div {
    let (color, background) = line.kind.colors();
    let drawn = long_line::drawn(text).into_owned();
    let gutter = |number: Option<u32>| {
        div()
            .flex_shrink_0()
            .w(theme::scaled(GUTTER_PADDING + DIGIT_WIDTH * digits as f32))
            .pr_2()
            .flex()
            .justify_end()
            .text_color(rgb(theme::colors().muted))
            .children(number.map(|number| number.to_string()))
    };
    theme::row()
        .h(px(theme::metric(DIFF_LINE_HEIGHT)))
        .min_w_full()
        .flex_shrink_0()
        .whitespace_nowrap()
        .when_some(background, |row, background| row.bg(rgb(background)))
        .when(digits > 0, |row| {
            row.child(gutter(line.old)).child(gutter(line.new))
        })
        .child(
            div()
                // How the tests tell where a line's text is drawn.
                .debug_selector(|| format!("diff-text-{}", line.range.start))
                .px_3()
                .text_color(rgb(color))
                .child(drawn),
        )
}
