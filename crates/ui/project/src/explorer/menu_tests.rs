//! A right press on a tree row asks the window for that row's menu, hanging from the row.

use super::{
    ExplorerEvent,
    tests::{Holder, tree},
};
use gpui::{Modifiers, MouseButton, TestAppContext, point, px};
use std::{cell::RefCell, path::PathBuf, rc::Rc};

#[gpui::test]
fn component_a_right_press_on_a_row_asks_for_its_menu(cx: &mut TestAppContext) {
    let (_root, explorer, _) = tree(cx);
    let asked = Rc::new(RefCell::new(Vec::new()));
    let seen = asked.clone();
    cx.update(|cx| {
        cx.subscribe(&explorer, move |_, event: &ExplorerEvent, _| {
            seen.borrow_mut().push(event.clone())
        })
        .detach()
    });
    let held = explorer.clone();
    let (_, window) = cx.add_window_view(|_, _| Holder(held));
    window.run_until_parked();
    let row = explorer.read_with(window, |explorer, _| {
        explorer.controls.borrow()["file:README.md"].clone()
    });
    let middle = point(px(row.x + row.width / 2.), px(row.y + row.height / 2.));
    window.simulate_mouse_down(middle, MouseButton::Right, Modifiers::none());
    window.simulate_mouse_up(middle, MouseButton::Right, Modifiers::none());
    assert_eq!(
        *asked.borrow(),
        [ExplorerEvent::Menu {
            path: PathBuf::from("README.md"),
            anchor: "file:README.md".into(),
        }]
    );
}
