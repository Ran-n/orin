// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/24 11:25:46.770986
//+ Revised: 	2026/11/24 11:25:46.770986
// -----------------------------------------------------------------------------

//! Where the tree is scrolled, across restarts: put back once its folders are read, and remembered
//! as it moves.

use super::scrolling::{draw, large_tree_at, scroll_to, top};
use super::*;
use crate::shared::SharedAccess;
use gpui::{ListOffset, VisualTestContext};

fn at(row: usize) -> ListOffset {
    ListOffset {
        item_ix: row,
        offset_in_item: px(0.),
    }
}

fn remembered(explorer: &Entity<Explorer>, cx: &mut VisualTestContext) -> usize {
    explorer.read_with(cx, |explorer, cx| explorer.settings(cx).tree_row)
}

#[gpui::test]
fn component_the_tree_comes_back_to_its_row(cx: &mut TestAppContext) {
    let (explorer, cx) = large_tree_at(300, cx);
    assert_eq!(top(&explorer, cx).0, "file0300");
    assert_eq!(remembered(&explorer, cx), 300);
}

#[gpui::test]
fn component_a_tree_with_fewer_rows_shows_its_end(cx: &mut TestAppContext) {
    let (explorer, cx) = large_tree_at(5_000, cx);
    let rows = explorer.read_with(cx, |explorer, _| explorer.list.rows.len());
    let row = remembered(&explorer, cx);
    assert!(row > 900 && row < rows, "{row} of {rows}");
}

#[gpui::test]
fn component_the_row_is_remembered_as_the_tree_scrolls(cx: &mut TestAppContext) {
    let (explorer, cx) = large_tree_at(0, cx);
    scroll_to(&explorer, cx, at(120));
    assert_eq!(remembered(&explorer, cx), 120);
    explorer.read_with(cx, |explorer, cx| {
        assert!(
            explorer.shared.read(cx).dirty.is_some(),
            "and is saved soon"
        )
    });
    scroll_to(&explorer, cx, at(0));
    assert_eq!(remembered(&explorer, cx), 0);
}

#[gpui::test]
fn component_the_place_waits_for_the_folders_above_it(cx: &mut TestAppContext) {
    // Put back at once, it would be another row's when the folder above it fills in.
    let (_root, explorer, shared) = tree(cx);
    shared.update(cx, |shared, _| {
        shared.workers = Some(Workers::new(1, 1).unwrap());
        shared.settings.tree_row = 2;
    });
    let model = explorer.read_with(cx, |explorer, _| explorer.project.clone());
    model.update(cx, |model, cx| model.load_directory("unread".into(), cx));
    let held = explorer.clone();
    let (_, cx) = cx.add_window_view(|_, _| Holder(held));
    cx.simulate_resize(gpui::size(px(300.), px(60.)));
    draw(cx);
    let row = |cx: &mut VisualTestContext| {
        explorer.read_with(cx, |explorer, _| {
            explorer.list.state.logical_scroll_top().item_ix
        })
    };
    assert_eq!((row(cx), remembered(&explorer, cx)), (0, 2), "still read");
    model.update(cx, |model, cx| {
        let listed = vec![file("unread/a.rs"), file("unread/b.rs")];
        model.directory_listed("unread".into(), Ok(listed), cx)
    });
    draw(cx);
    assert_eq!((row(cx), remembered(&explorer, cx)), (2, 2));
}

#[gpui::test]
fn component_a_tree_scrolled_meanwhile_stays_where_it_is(cx: &mut TestAppContext) {
    let (_root, explorer, shared) = tree(cx);
    shared.update(cx, |shared, _| {
        shared.workers = Some(Workers::new(1, 1).unwrap());
        shared.settings.tree_row = 3;
    });
    let model = explorer.read_with(cx, |explorer, _| explorer.project.clone());
    model.update(cx, |model, cx| model.load_directory("unread".into(), cx));
    let held = explorer.clone();
    let (_, cx) = cx.add_window_view(|_, _| Holder(held));
    cx.simulate_resize(gpui::size(px(300.), px(60.)));
    draw(cx);
    scroll_to(&explorer, cx, at(1));
    assert_eq!(remembered(&explorer, cx), 1);
    model.update(cx, |model, cx| {
        model.directory_listed("unread".into(), Ok(Vec::new()), cx)
    });
    draw(cx);
    assert_eq!(remembered(&explorer, cx), 1);
}
