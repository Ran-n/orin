// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/21 18:55:29.958351
//+ Revised: 	2026/11/24 11:25:48.066993
// -----------------------------------------------------------------------------

//! The preview as a virtual list: a long file lays out only the blocks near the screen, a new
//! parse of the same file keeps its place, and another file starts at the top.

use super::{Links, PreviewList};
use gpui::{
    Context, IntoElement, ListOffset, Render, TestAppContext, VisualTestContext, Window, div,
    prelude::*, px,
};
use orin_markdown::{self as markdown, Block};
use std::{path::PathBuf, rc::Rc};

/// Paragraphs in the long file; far more than any window shows.
const PARAGRAPHS: usize = 2000;

/// A window showing one file's preview.
struct Preview {
    list: PreviewList,
    file: PathBuf,
    blocks: Rc<[Block]>,
}

impl Render for Preview {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let links = Links {
            open: Rc::new(|_, _, _| {}),
            controls: Default::default(),
        };
        div()
            .size_full()
            .child(self.list.element(&self.file, self.blocks.clone(), links))
    }
}

fn long_file() -> Rc<[Block]> {
    let source: String = (0..PARAGRAPHS)
        .map(|index| format!("Paragraph {index}.\n\n"))
        .collect();
    markdown::parse(&source).into()
}

fn show(cx: &mut TestAppContext) -> (gpui::Entity<Preview>, &mut VisualTestContext) {
    let (view, cx) = cx.add_window_view(|_, _| Preview {
        list: PreviewList::default(),
        file: PathBuf::from("LONG.md"),
        blocks: long_file(),
    });
    cx.run_until_parked();
    (view, cx)
}

/// Swap the shown parse (and file) and draw again.
fn replace(view: &gpui::Entity<Preview>, cx: &mut VisualTestContext, file: &str) {
    view.update(cx, |preview, cx| {
        preview.file = PathBuf::from(file);
        preview.blocks = long_file();
        cx.notify();
    });
    cx.run_until_parked();
}

fn top(view: &gpui::Entity<Preview>, cx: &mut VisualTestContext) -> usize {
    view.read_with(cx, |preview, _| {
        preview.list.state.logical_scroll_top().item_ix
    })
}

#[gpui::test]
fn component_a_long_file_lays_out_only_the_blocks_near_the_screen(cx: &mut TestAppContext) {
    let (view, cx) = show(cx);
    view.read_with(cx, |preview, _| {
        assert_eq!(preview.list.state.item_count(), PARAGRAPHS);
        assert!(
            preview.list.state.bounds_for_item(0).is_some(),
            "the first block is drawn"
        );
        assert!(
            preview.list.state.bounds_for_item(PARAGRAPHS - 1).is_none(),
            "the last block is never laid out"
        );
    });
}

#[gpui::test]
fn component_a_new_parse_keeps_the_place_and_another_file_starts_at_the_top(
    cx: &mut TestAppContext,
) {
    let (view, cx) = show(cx);
    view.update(cx, |preview, cx| {
        preview.list.state.scroll_to(ListOffset {
            item_ix: 500,
            offset_in_item: px(0.),
        });
        cx.notify();
    });
    cx.run_until_parked();
    replace(&view, cx, "LONG.md");
    assert_eq!(top(&view, cx), 500, "the same file, parsed again");
    replace(&view, cx, "OTHER.md");
    assert_eq!(top(&view, cx), 0, "another file");
}

#[gpui::test]
fn component_an_empty_file_shows_its_note(cx: &mut TestAppContext) {
    let (view, cx) = show(cx);
    view.update(cx, |preview, cx| {
        preview.blocks = Rc::from(Vec::new());
        cx.notify();
    });
    cx.run_until_parked();
    view.read_with(cx, |preview, _| {
        assert_eq!(preview.list.state.item_count(), 1);
        assert!(preview.list.state.bounds_for_item(0).is_some());
    });
}

/// How tall the preview of `source`, a single block, is drawn.
fn height(view: &gpui::Entity<Preview>, cx: &mut VisualTestContext, source: &str) -> f32 {
    view.update(cx, |preview, cx| {
        preview.blocks = markdown::parse(source).into();
        cx.notify();
    });
    cx.run_until_parked();
    view.read_with(cx, |preview, _| {
        assert_eq!(preview.list.state.item_count(), 1);
        let block = preview.list.state.bounds_for_item(0).expect("drawn");
        block.size.height.into()
    })
}

#[gpui::test]
fn regression_a_loose_list_is_drawn_with_space_between_its_items(cx: &mut TestAppContext) {
    // Loose and tight lists looked the same.
    let (view, cx) = show(cx);
    let tight = height(&view, cx, "- a\n- b\n- c\n");
    let loose = height(&view, cx, "- a\n\n- b\n\n- c\n");
    let margin = crate::theme::metric(super::PREVIEW.paragraph);
    assert!(
        (loose - tight - 2.0 * margin).abs() < 1.0,
        "{tight} {loose}"
    );
    let two_paragraphs = height(&view, cx, "- a\n\n  b\n- c\n");
    assert!(
        (two_paragraphs - loose).abs() < 1.0,
        "{two_paragraphs} {loose}"
    );
}
