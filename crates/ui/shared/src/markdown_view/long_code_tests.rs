// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/25 16:28:54.881899
//+ Revised: 	2026/11/25 19:51:07.997824
// -----------------------------------------------------------------------------

//! Long code blocks: only the lines on screen are built, and they are placed as if all were.

use super::{Links, PreviewList, code::LONG_CODE};
use gpui::{
    Bounds, Context, Entity, IntoElement, Pixels, Point, Render, ScrollDelta, ScrollWheelEvent,
    TestAppContext, VisualTestContext, Window, div, point, prelude::*, px, size,
};
use orin_markdown::{self as markdown, Block};
use std::{path::PathBuf, rc::Rc};

/// Lines in the long block; far more than any window shows.
const LINES: usize = 10_000;

/// A wheel turned to see what is right of the view.
const SIDEWAYS: Point<Pixels> = point(px(-300.), px(0.));

/// A window showing one file's preview.
struct Preview {
    list: PreviewList,
    blocks: Rc<[Block]>,
}

impl Render for Preview {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let links = Links {
            open: Rc::new(|_, _, _| {}),
            controls: Default::default(),
        };
        let file = PathBuf::from("CODE.md");
        div()
            .size_full()
            .child(self.list.element(&file, self.blocks.clone(), links))
    }
}

/// The preview of a fence of `lines` lines, in a window 600 pixels tall.
fn fence(lines: usize, cx: &mut TestAppContext) -> (Entity<Preview>, &mut VisualTestContext) {
    let code: String = (0..lines).map(|line| format!("line {line}\n")).collect();
    let source = format!("```\n{code}```\n");
    let (view, cx) = cx.add_window_view(|_, _| Preview {
        list: PreviewList::default(),
        blocks: markdown::parse(&source).into(),
    });
    cx.simulate_resize(size(px(800.), px(600.)));
    cx.run_until_parked();
    (view, cx)
}

/// Where the line numbered `line` is drawn, if it was built.
fn line(line: usize, cx: &mut VisualTestContext) -> Option<Bounds<Pixels>> {
    cx.debug_bounds(format!("code-line-{line}").leak())
}

fn height(view: &Entity<Preview>, cx: &mut VisualTestContext) -> f32 {
    view.read_with(cx, |preview, _| {
        let block = preview.list.state.bounds_for_item(0).expect("drawn");
        block.size.height.into()
    })
}

#[gpui::test]
fn regression_a_long_code_block_builds_only_the_lines_on_screen(cx: &mut TestAppContext) {
    // Every line of a block in view was built and shaped, for every frame.
    let (_view, cx) = fence(LINES, cx);
    assert!(line(0, cx).is_some(), "the first line is drawn");
    assert!(line(LINES - 1, cx).is_none(), "the last is never built");
    let built = (0..LINES).filter(|at| line(*at, cx).is_some()).count();
    assert!(built < 300, "{built} lines built");
}

#[gpui::test]
fn component_a_long_block_is_as_tall_as_its_lines(cx: &mut TestAppContext) {
    let (short, short_cx) = fence(LONG_CODE - 1, cx);
    let before = height(&short, short_cx);
    let (long, long_cx) = fence(LINES, cx);
    let after = height(&long, long_cx);
    let line = crate::theme::metric(super::PREVIEW.code_line);
    let more = (LINES - (LONG_CODE - 1)) as f32 * line;
    assert!((after - before - more).abs() < 1., "{before} {after}");
}

#[gpui::test]
fn component_the_lines_of_a_long_block_are_where_a_short_ones_are(cx: &mut TestAppContext) {
    let (_short, short_cx) = fence(LONG_CODE - 1, cx);
    let short = [0, 1, 20].map(|at| line(at, short_cx).expect("drawn"));
    let (_long, long_cx) = fence(LINES, cx);
    let long = [0, 1, 20].map(|at| line(at, long_cx).expect("drawn"));
    let corners = |lines: [Bounds<Pixels>; 3]| lines.map(|line| (line.origin, line.size.height));
    assert_eq!(corners(short), corners(long));
}

#[gpui::test]
fn component_scrolling_builds_the_lines_that_come_into_view(cx: &mut TestAppContext) {
    let (_view, cx) = fence(LINES, cx);
    let down = crate::theme::metric(super::PREVIEW.code_line) * 5_000.;
    cx.simulate_event(ScrollWheelEvent {
        position: point(px(100.), px(100.)),
        delta: ScrollDelta::Pixels(point(px(0.), px(-down))),
        ..ScrollWheelEvent::default()
    });
    cx.run_until_parked();
    let shown = line(5_005, cx).expect("scrolled to");
    assert!(shown.top() > px(0.) && shown.bottom() < px(600.));
    // The test window remembers every line ever drawn, so this asks for one only scrolled past.
    assert!(line(2_500, cx).is_none(), "scrolled past, never built");
}

/// How far a wheel turned by `by` moves the first line of `code` sideways.
fn moved_sideways(code: &str, by: Point<Pixels>, cx: &mut TestAppContext) -> f32 {
    let (view, cx) = fence(1, cx);
    let blocks = markdown::parse(&format!("```\n{code}```\n"));
    view.update(cx, |preview, cx| {
        preview.blocks = blocks.into();
        cx.notify();
    });
    cx.run_until_parked();
    let before = line(0, cx).expect("drawn").left();
    cx.simulate_event(ScrollWheelEvent {
        position: point(px(100.), px(60.)),
        delta: ScrollDelta::Pixels(by),
        ..ScrollWheelEvent::default()
    });
    cx.run_until_parked();
    f32::from(before - line(0, cx).expect("drawn").left())
}

#[gpui::test]
fn regression_a_short_block_scrolls_to_the_end_of_its_longest_line(cx: &mut TestAppContext) {
    // Its lines were as wide as the block, so there was nothing to scroll to.
    let code = format!("x\n{}\n", "wide ".repeat(400));
    assert_eq!(moved_sideways(&code, SIDEWAYS, cx), 300.);
}

#[gpui::test]
fn component_a_long_block_scrolls_to_the_end_of_its_longest_line(cx: &mut TestAppContext) {
    let code = format!("{}{}\n", "x\n".repeat(LINES), "wide ".repeat(400));
    assert_eq!(moved_sideways(&code, SIDEWAYS, cx), 300.);
}

#[gpui::test]
fn regression_a_long_block_scrolls_to_the_end_of_its_widest_line(cx: &mut TestAppContext) {
    // The line with the most characters set the width: the end of one with fewer but wider
    // characters couldn't be reached.
    let far = point(px(-10_000.), px(0.));
    let many = "x\n".repeat(LINES);
    let wide = "🌱".repeat(100);
    let alone = moved_sideways(&format!("{many}{wide}\n"), far, cx);
    let narrow = "a".repeat(120);
    let both = moved_sideways(&format!("{many}{narrow}\n{wide}\n"), far, cx);
    assert!(alone > 0., "{alone}");
    assert_eq!(both, alone);
}

#[gpui::test]
fn component_a_wheel_turned_down_never_scrolls_a_block_sideways(cx: &mut TestAppContext) {
    let code = format!("x\n{}\n", "wide ".repeat(400));
    let down = point(px(0.), px(-300.));
    assert_eq!(moved_sideways(&code, down, cx), 0.);
}

#[gpui::test]
fn component_a_block_that_fits_does_not_scroll_sideways(cx: &mut TestAppContext) {
    for code in ["x\n".to_owned(), "x\n".repeat(LINES)] {
        assert_eq!(moved_sideways(&code, SIDEWAYS, cx), 0.);
    }
}
