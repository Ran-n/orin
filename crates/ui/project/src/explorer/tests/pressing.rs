// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/26 11:12:57.321270
//+ Revised: 	2026/11/26 15:30:45.361959
// -----------------------------------------------------------------------------

//! Pressing a folder's row with the mouse.

use super::scrolling::draw;
use super::*;
use gpui::{Modifiers, MouseButton, MouseDownEvent, VisualTestContext, point};

/// Press the row `id` as press `count` of a multiple click.
fn press_row(explorer: &Entity<Explorer>, (id, count): (&str, usize), cx: &mut VisualTestContext) {
    let row = explorer.read_with(cx, |explorer, _| explorer.controls.borrow()[id].clone());
    cx.simulate_event(MouseDownEvent {
        button: MouseButton::Left,
        position: point(px(row.x + row.width / 2.), px(row.y + row.height / 2.)),
        modifiers: Modifiers::none(),
        click_count: count,
        first_mouse: false,
    });
    draw(cx);
}

#[gpui::test]
fn regression_a_double_click_on_a_folder_closes_it_once(cx: &mut TestAppContext) {
    // Each press toggled it, so a double click closed the folder and opened it again.
    let (_root, explorer, shared) = tree(cx);
    let held = explorer.clone();
    let (_, window) = cx.add_window_view(|_, _| Holder(held));
    draw(window);
    press_row(&explorer, ("folder:src", 1), window);
    press_row(&explorer, ("folder:src", 2), window);
    shared.read_with(window, |shared, _| {
        let open = &shared.settings.expanded_folders;
        assert!(!open.contains(&PathBuf::from("src")), "{open:?}");
    });
}
