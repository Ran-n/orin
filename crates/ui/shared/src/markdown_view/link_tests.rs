// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/24 11:25:48.004752
//+ Revised: 	2026/11/24 11:25:48.004752
// -----------------------------------------------------------------------------

//! Links from the keyboard: the order Tab takes them in, what Enter and Space open, and one out of
//! sight brought into view.

mod rows;

use super::{LinkOpener, Links, PreviewList};
use crate::controls::{Controls, tab_moves_focus};
use gpui::{
    Context, Entity, FocusHandle, IntoElement, Render, TestAppContext, VisualTestContext, Window,
    div, prelude::*, px, size,
};
use orin_markdown::{self as markdown, Block};
use std::{cell::RefCell, path::PathBuf, rc::Rc};

/// A window showing a Markdown preview, and what its links opened.
struct Page {
    list: PreviewList,
    blocks: Rc<[Block]>,
    controls: Controls,
    focus: FocusHandle,
    opened: Rc<RefCell<Vec<String>>>,
}

impl Render for Page {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        self.controls.borrow_mut().clear();
        let opened = self.opened.clone();
        let open: LinkOpener = Rc::new(move |destination, _, _| {
            opened.borrow_mut().push(destination.to_owned());
        });
        let links = Links {
            open,
            controls: self.controls.clone(),
        };
        let file = PathBuf::from("LINKS.md");
        tab_moves_focus(div().size_full().track_focus(&self.focus)).child(self.list.element(
            &file,
            self.blocks.clone(),
            links,
        ))
    }
}

fn page<'a>(source: &str, cx: &'a mut TestAppContext) -> (Entity<Page>, &'a mut VisualTestContext) {
    let blocks = markdown::parse(source).into();
    let (view, cx) = cx.add_window_view(|_, cx| Page {
        list: PreviewList::default(),
        blocks,
        controls: Controls::default(),
        focus: cx.focus_handle(),
        opened: Rc::default(),
    });
    cx.simulate_resize(size(px(400.), px(300.)));
    cx.update(|window, cx| window.focus(&view.read(cx).focus));
    cx.run_until_parked();
    (view, cx)
}

fn opened(view: &Entity<Page>, cx: &mut VisualTestContext) -> Vec<String> {
    view.read_with(cx, |page, _| page.opened.borrow().clone())
}

/// Press `keys`, drawing between them as a person sees it.
fn press(keys: &[&str], cx: &mut VisualTestContext) {
    for key in keys {
        cx.simulate_keystrokes(key);
        cx.run_until_parked();
    }
}

#[gpui::test]
fn component_tab_takes_the_links_in_reading_order(cx: &mut TestAppContext) {
    let source = "See [one](one.md) and [two](two.md).\n\n- [three](three.md)\n";
    let (view, cx) = page(source, cx);
    press(&["tab", "enter", "tab", "space", "tab", "enter"], cx);
    assert_eq!(opened(&view, cx), ["one.md", "two.md", "three.md"]);
    press(&["shift-tab", "enter"], cx);
    assert_eq!(opened(&view, cx).last().unwrap(), "two.md");
}

#[gpui::test]
fn component_links_in_headings_quotes_and_tables_are_reached(cx: &mut TestAppContext) {
    let source = "# [head](h)\n\n> [quote](q)\n\n| a |\n|---|\n| [cell](c) |\n";
    let (view, cx) = page(source, cx);
    press(&["tab", "enter", "tab", "enter", "tab", "enter"], cx);
    assert_eq!(opened(&view, cx), ["h", "q", "c"]);
}

#[gpui::test]
fn component_a_link_without_text_is_not_a_stop(cx: &mut TestAppContext) {
    let (view, cx) = page("[](empty) then [one](one)\n", cx);
    press(&["tab", "enter"], cx);
    assert_eq!(opened(&view, cx), ["one"]);
}

#[gpui::test]
fn component_other_keys_open_nothing(cx: &mut TestAppContext) {
    let (view, cx) = page("[one](one)\n", cx);
    press(&["tab", "a", "ctrl-enter", "escape"], cx);
    assert!(opened(&view, cx).is_empty());
}

#[gpui::test]
fn component_a_link_under_the_edge_is_brought_into_view(cx: &mut TestAppContext) {
    /// The row of the link, below more text than the window shows.
    const ROW: usize = 30;
    let source = format!("{}[last](last)\n\nend\n", "text\n\n".repeat(ROW));
    let (view, cx) = page(&source, cx);
    let state = view.read_with(cx, |page, _| page.list.state.clone());
    let edge = state.viewport_bounds().bottom();
    // Until the link's row starts to show.
    for _ in 0..2_000 {
        let row = state.bounds_for_item(ROW);
        if row.is_some_and(|row| row.top() + px(24.) < edge) {
            break;
        }
        state.scroll_by(px(4.));
        cx.update(|window, _| window.refresh());
        cx.run_until_parked();
    }
    let drawn = |cx: &mut VisualTestContext| {
        view.read_with(cx, |page, _| {
            let controls = page.controls.borrow();
            controls.values().next().map(|link| link.height)
        })
    };
    let cut = drawn(cx).expect("drawn");
    press(&["tab"], cx);
    let shown = drawn(cx).expect("drawn");
    assert!(shown > cut, "{shown} of it, not only {cut}");
    press(&["enter"], cx);
    assert_eq!(opened(&view, cx), ["last"]);
}

#[gpui::test]
fn component_a_link_already_in_view_moves_nothing(cx: &mut TestAppContext) {
    let (view, cx) = page("[one](one)\n", cx);
    let state = view.read_with(cx, |page, _| page.list.state.clone());
    press(&["tab"], cx);
    let top = state.logical_scroll_top();
    assert_eq!((top.item_ix, top.offset_in_item), (0, px(0.)));
}
