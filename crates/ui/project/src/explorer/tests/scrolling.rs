// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/23 19:20:57.251468
//+ Revised: 	2026/11/26 06:01:29.134179
// -----------------------------------------------------------------------------

//! The tree as a virtual list: what is drawn of a large folder, where a refresh leaves it, and the
//! row of the arrow keys brought into view.

use super::*;
use crate::{explorer::MAX_ENTRIES, explorer::keyboard::Step, theme};
use gpui::{ListOffset, VisualTestContext, px, size};

/// What the window shows, and the rows it holds at most.
const HEIGHT: f32 = 600.0;

/// Entries in the large folder; more than the tree lists of one.
const ENTRIES: usize = 4000;

/// A window over a project of `ENTRIES` files, as far as the tree lists them.
fn large_tree(cx: &mut TestAppContext) -> (Entity<Explorer>, &mut VisualTestContext) {
    large_tree_at(0, cx)
}

/// [`large_tree`] as a restart finds it: last shown from `row`.
pub(super) fn large_tree_at(
    row: usize,
    cx: &mut TestAppContext,
) -> (Entity<Explorer>, &mut VisualTestContext) {
    let (_root, explorer, shared) = tree(cx);
    shared.update(cx, |shared, _| shared.settings.tree_row = row);
    let model = explorer.read_with(cx, |explorer, _| explorer.project.clone());
    model.update(cx, |model, _| model.entries.clear());
    read_files(&model, cx, (0..ENTRIES).collect());
    let held = explorer.clone();
    let (_, window) = cx.add_window_view(|_, _| Holder(held));
    window.simulate_resize(size(px(300.), px(HEIGHT)));
    draw(window);
    (explorer, window)
}

fn file_named(number: usize) -> Entry {
    let name = format!("file{number:04}");
    Entry {
        relative_path: PathBuf::from(&name),
        name,
        is_dir: false,
    }
}

/// Read the project again: it now holds these files.
fn show_files(explorer: &Entity<Explorer>, cx: &mut VisualTestContext, numbers: Vec<usize>) {
    let model = explorer.read_with(cx, |explorer, _| explorer.project.clone());
    read_files(&model, cx, numbers);
    draw(cx);
}

fn read_files(model: &Entity<ProjectModel>, cx: &mut TestAppContext, numbers: Vec<usize>) {
    model.update(cx, |model, cx| {
        let entries = numbers.into_iter().map(file_named).collect();
        model.entries.insert(PathBuf::new(), entries);
        cx.notify();
    });
}

pub(super) fn draw(cx: &mut VisualTestContext) {
    cx.run_until_parked();
    cx.update(|window, cx| {
        window.refresh();
        window.draw(cx).clear();
    });
}

pub(super) fn scroll_to(
    explorer: &Entity<Explorer>,
    cx: &mut VisualTestContext,
    offset: ListOffset,
) {
    explorer.update(cx, |explorer, cx| {
        explorer.list.state.scroll_to(offset);
        cx.notify();
    });
    draw(cx);
}

/// The path of the row at the top, and how far it is scrolled.
pub(super) fn top(explorer: &Entity<Explorer>, cx: &mut VisualTestContext) -> (String, f32) {
    explorer.read_with(cx, |explorer, _| {
        let top = explorer.list.state.logical_scroll_top();
        let TreeRow::Entry(entry, _) = &explorer.list.rows[top.item_ix] else {
            panic!("a note is at the top");
        };
        (entry.name.clone(), top.offset_in_item.into())
    })
}

/// Whether the row at `index` is fully on screen.
fn on_screen(explorer: &Entity<Explorer>, cx: &mut VisualTestContext, index: usize) -> bool {
    explorer.read_with(cx, |explorer, _| {
        let state = &explorer.list.state;
        let screen = state.viewport_bounds();
        state
            .bounds_for_item(index)
            .is_some_and(|row| row.top() >= screen.top() && row.bottom() <= screen.bottom())
    })
}

#[gpui::test]
fn component_a_folder_of_thousands_draws_only_the_rows_on_screen(cx: &mut TestAppContext) {
    let (explorer, cx) = large_tree(cx);
    // Only what the next drawing draws, not the tree shown before it.
    explorer.update(cx, |explorer, _| explorer.controls.borrow_mut().clear());
    draw(cx);
    let drawn = explorer.read_with(cx, |explorer, _| {
        let state = &explorer.list.state;
        assert_eq!(state.item_count(), MAX_ENTRIES + 1, "and the note");
        assert!(state.bounds_for_item(0).is_some());
        assert!(
            state.bounds_for_item(MAX_ENTRIES).is_none(),
            "never laid out"
        );
        let controls = explorer.controls.borrow();
        controls.keys().filter(|id| id.starts_with("file:")).count()
    });
    let fitting = HEIGHT / theme::metric(theme::ROW_HEIGHT);
    assert!(drawn > 10, "{drawn}");
    assert!(drawn as f32 <= fitting + 2.0, "{drawn} of {fitting}");
}

#[gpui::test]
fn component_a_refresh_keeps_the_rows_where_they_are(cx: &mut TestAppContext) {
    let (explorer, cx) = large_tree(cx);
    let place = ListOffset {
        item_ix: 500,
        offset_in_item: px(5.),
    };
    scroll_to(&explorer, cx, place);
    assert_eq!(top(&explorer, cx), ("file0500".into(), 5.0));
    show_files(&explorer, cx, (0..ENTRIES).collect());
    assert_eq!(top(&explorer, cx), ("file0500".into(), 5.0), "unchanged");
    // Files gone above and below the screen at once.
    show_files(&explorer, cx, (3..900).filter(|n| *n != 800).collect());
    assert_eq!(top(&explorer, cx), ("file0500".into(), 5.0), "moved up");
    show_files(&explorer, cx, (0..900).filter(|n| *n != 500).collect());
    assert_eq!(top(&explorer, cx), ("file0501".into(), 0.0), "the next row");
}

#[gpui::test]
fn component_a_tree_at_its_start_stays_there(cx: &mut TestAppContext) {
    let (explorer, cx) = large_tree(cx);
    show_files(&explorer, cx, (5..ENTRIES).collect());
    show_files(&explorer, cx, (0..ENTRIES).collect());
    assert_eq!(top(&explorer, cx), ("file0000".into(), 0.0));
}

#[gpui::test]
fn component_a_shorter_tree_shows_its_end(cx: &mut TestAppContext) {
    let (explorer, cx) = large_tree(cx);
    let place = ListOffset {
        item_ix: 900,
        offset_in_item: px(0.),
    };
    scroll_to(&explorer, cx, place);
    show_files(&explorer, cx, (0..100).collect());
    assert!(on_screen(&explorer, cx, 99));
    assert!(!on_screen(&explorer, cx, 0));
}

#[gpui::test]
fn component_the_row_of_the_arrow_keys_is_brought_into_view(cx: &mut TestAppContext) {
    let (explorer, cx) = large_tree(cx);
    let step = |step: Step, cx: &mut VisualTestContext| {
        explorer.update(cx, |explorer, cx| explorer.step(step, cx));
        draw(cx);
    };
    for index in 1..=60 {
        step(Step::Next, cx);
        assert!(on_screen(&explorer, cx, index), "row {index}");
    }
    let (first, _) = top(&explorer, cx);
    step(Step::Previous, cx);
    assert_eq!(top(&explorer, cx).0, first, "already on screen");
    step(Step::Last, cx);
    assert!(on_screen(&explorer, cx, MAX_ENTRIES - 1));
    step(Step::First, cx);
    assert!(on_screen(&explorer, cx, 0));
    // Measured at both ends now, but not between them.
    step(Step::Last, cx);
    assert!(on_screen(&explorer, cx, MAX_ENTRIES - 1));
    step(Step::Previous, cx);
    assert!(on_screen(&explorer, cx, MAX_ENTRIES - 2));
}

#[gpui::test]
fn regression_tab_into_the_tree_brings_the_row_of_the_keys_into_view(cx: &mut TestAppContext) {
    // The ring was drawn out of sight.
    let (_root, explorer, _) = tree(cx);
    let held = explorer.clone();
    let (_, cx) = cx.add_window_view(|_, _| TreeAndArea {
        explorer: held,
        controls: Default::default(),
        scroll: ScrollHandle::new(),
    });
    cx.simulate_resize(size(px(300.), px(HEIGHT)));
    show_files(&explorer, cx, (0..ENTRIES).collect());
    explorer.update(cx, |explorer, _| explorer.cursor = Some("file0900".into()));
    let focus = explorer.read_with(cx, |explorer, _| explorer.focus.clone());
    cx.update(|window, _| window.focus(&focus));
    draw(cx);
    assert!(!on_screen(&explorer, cx, 900));
    cx.simulate_keystrokes("tab shift-tab");
    draw(cx);
    assert!(on_screen(&explorer, cx, 900));
}

#[gpui::test]
fn regression_another_folder_opens_at_its_start(cx: &mut TestAppContext) {
    // It opened where the folder before was scrolled to, or at its end, and was saved there.
    let (explorer, cx) = large_tree(cx);
    let place = ListOffset {
        item_ix: 500,
        offset_in_item: px(0.),
    };
    scroll_to(&explorer, cx, place);
    let shared = explorer.read_with(cx, |explorer, _| explorer.shared.clone());
    shared.update(cx, |shared, _| shared.settings.forget_folder());
    let model = explorer.read_with(cx, |explorer, _| explorer.project.clone());
    model.update(cx, |model, cx| {
        model.advance();
        let entries = (0..ENTRIES)
            .map(|number| Entry {
                relative_path: PathBuf::from(format!("next{number:04}")),
                name: format!("next{number:04}"),
                is_dir: false,
            })
            .collect();
        model.entries.insert(PathBuf::new(), entries);
        cx.notify();
    });
    draw(cx);
    assert_eq!(top(&explorer, cx), ("next0000".into(), 0.0));
}
