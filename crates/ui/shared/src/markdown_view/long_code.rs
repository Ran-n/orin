// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/25 16:35:06.349077
//+ Revised: 	2026/11/25 19:51:07.942738
// -----------------------------------------------------------------------------

//! Draws a long code block: it takes the room of all its lines, but only the ones on screen are
//! built, so a ten-thousand-line log costs a frame what a short block does.

use super::{code::code_line, tokens::CodeTokens};
use crate::{long_line::drawn_columns, theme};
use gpui::{
    AnyElement, App, AvailableSpace, Bounds, Pixels, Window, canvas, div, point, prelude::*, px,
    size,
};
use std::{ops::Range, rc::Rc};

/// The lines of a long block and how tall each is drawn.
struct LongCode {
    code: Rc<str>,
    lines: Vec<Range<usize>>,
    tokens: CodeTokens,
    line_height: f32,
}

/// The lines of `code`, as tall and as wide as they would be all built.
pub(super) fn long_code(code: &str, tokens: CodeTokens, line_height: f32) -> Vec<AnyElement> {
    let long = LongCode {
        code: code.into(),
        lines: line_ranges(code),
        tokens,
        line_height,
    };
    // The widest line gives the block its width, which is how far it scrolls sideways.
    let width = div().h_0().invisible().child(long.line(long.widest()));
    vec![width.into_any_element(), long.into_element()]
}

/// Where each line of `code` is, without its line break.
fn line_ranges(code: &str) -> Vec<Range<usize>> {
    let mut start = 0;
    code.split('\n')
        .map(|line| {
            let range = start..start + line.len();
            start = range.end + 1;
            range
        })
        .collect()
}

impl LongCode {
    /// The line that takes the most columns.
    fn widest(&self) -> usize {
        let columns = |range: &Range<usize>| drawn_columns(&self.code[range.clone()]);
        let lines = self.lines.iter().enumerate();
        lines
            .max_by_key(|(_, range)| columns(range))
            .map_or(0, |(index, _)| index)
    }

    /// Line `index` as an element.
    fn line(&self, index: usize) -> AnyElement {
        let tokens = self.tokens.get(index).map_or(&[][..], Vec::as_slice);
        let text = &self.code[self.lines[index].clone()];
        code_line((index, text), tokens, self.line_height)
    }

    /// The block's room, in which the lines on screen are built once it is known where it is.
    fn into_element(self) -> AnyElement {
        let height = theme::scaled(self.line_height) * self.lines.len() as f32;
        canvas(
            move |bounds, window, cx| self.build_shown(bounds, window, cx),
            |_, lines, window, cx| {
                for mut line in lines {
                    line.paint(window, cx);
                }
            },
        )
        .w_full()
        .h(height)
        .into_any_element()
    }

    /// The lines on screen, laid out where they belong in `bounds`.
    fn build_shown(
        &self,
        bounds: Bounds<Pixels>,
        window: &mut Window,
        cx: &mut App,
    ) -> Vec<AnyElement> {
        let height = theme::scaled(self.line_height);
        let shown = shown_lines(bounds, window.content_mask().bounds, height);
        let room = size(bounds.size.width.into(), AvailableSpace::MinContent);
        (shown.start..shown.end.min(self.lines.len()))
            .map(|index| {
                let mut line = self.line(index);
                line.layout_as_root(room, window, cx);
                let top = bounds.top() + height * index as f32;
                line.prepaint_at(point(bounds.left(), top), window, cx);
                line
            })
            .collect()
    }
}

/// The lines, each `height` tall from the top of `bounds`, that reach into `screen`.
fn shown_lines(bounds: Bounds<Pixels>, screen: Bounds<Pixels>, height: Pixels) -> Range<usize> {
    let top = (screen.top() - bounds.top()).max(px(0.));
    let bottom = (screen.bottom().min(bounds.bottom()) - bounds.top()).max(px(0.));
    if bottom <= top || height <= px(0.) {
        return 0..0;
    }
    (top / height).floor() as usize..(bottom / height).ceil() as usize
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The lines of a block of a hundred, 10 pixels each, placed at `top`, in a screen 0..200.
    fn shown(top: f32) -> Range<usize> {
        let block = Bounds::new(point(px(0.), px(top)), size(px(50.), px(1_000.)));
        let screen = Bounds::new(point(px(0.), px(0.)), size(px(50.), px(200.)));
        shown_lines(block, screen, px(10.))
    }

    #[test]
    fn unit_the_lines_on_screen_are_the_ones_that_reach_into_it() {
        assert_eq!(shown(0.), 0..20);
        assert_eq!(shown(-105.), 10..31, "a line cut at either edge counts");
        assert_eq!(shown(150.), 0..5);
        assert_eq!(shown(-950.), 95..100);
        assert!(shown(300.).is_empty(), "below");
        assert!(shown(-1_200.).is_empty(), "above");
    }

    #[test]
    fn unit_the_lines_are_cut_as_a_short_blocks_are() {
        for code in ["", "a", "a\n", "\n\n", "é\nbb\n\nc"] {
            let cut: Vec<&str> = line_ranges(code)
                .into_iter()
                .map(|range| &code[range])
                .collect();
            assert_eq!(cut, code.split('\n').collect::<Vec<_>>(), "{code:?}");
        }
    }
}
