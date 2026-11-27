// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/26 06:49:01.155990
//+ Revised: 	2026/11/26 15:30:46.622112
// -----------------------------------------------------------------------------

//! An open menu drawn headlessly: it follows its button when the layout moves it, so the button
//! still closes it.

use super::{draw, open, workbench};
use crate::{
    menus::{Menu, MenuPress},
    shared::SharedAccess,
    workspace::Workspace,
};
use gpui::{
    Entity, Modifiers, MouseButton, MouseDownEvent, TestAppContext, VisualTestContext, point, px,
};
use orin_settings::{RegionId, SidebarView};

const BUTTON: &str = "open-accounts";
const MENU: &str = "account-menu";

/// The right edge of the control `id` as last drawn.
fn right_edge(view: &Entity<Workspace>, id: &str, cx: &mut VisualTestContext) -> f32 {
    view.read_with(cx, |workspace, _| {
        let control = workspace.controls.borrow()[id].clone();
        control.x + control.width
    })
}

fn press(view: &Entity<Workspace>, id: &str, cx: &mut VisualTestContext) {
    press_counted(view, (id, 1), cx);
}

/// Press the control `id`, as press `count` of a multiple click.
fn press_counted(view: &Entity<Workspace>, (id, count): (&str, usize), cx: &mut VisualTestContext) {
    let control = view.read_with(cx, |workspace, _| workspace.controls.borrow()[id].clone());
    cx.simulate_event(MouseDownEvent {
        button: MouseButton::Left,
        position: point(
            px(control.x + control.width / 2.),
            px(control.y + control.height / 2.),
        ),
        modifiers: Modifiers::none(),
        click_count: count,
        first_mouse: false,
    });
}

#[gpui::test]
fn regression_an_open_menu_follows_its_button_and_the_button_still_closes_it(
    cx: &mut TestAppContext,
) {
    // It stayed where the button was when it opened: after a resize the button's press counted
    // as one outside the menu, closed it, and opened it again.
    let (view, cx, _folder) = open(workbench(), cx);
    draw(&view, 1440., cx);
    cx.update(|window, cx| {
        view.update(cx, |workspace, cx| {
            workspace.toggle_menu(MenuPress::new(Menu::Account, BUTTON), window, cx)
        })
    });
    draw(&view, 1440., cx);
    draw(&view, 1000., cx);
    draw(&view, 1000., cx);
    let (menu, button) = (right_edge(&view, MENU, cx), right_edge(&view, BUTTON, cx));
    // Within a pixel: the two boxes are measured from rounded layouts.
    assert!(
        (menu - button).abs() <= 1.0,
        "menu ends at {menu}, its button at {button}"
    );
    press(&view, BUTTON, cx);
    draw(&view, 1000., cx);
    view.read_with(cx, |workspace, _| assert!(workspace.menu.open.is_none()));
}

#[gpui::test]
fn regression_the_second_press_of_a_double_click_on_a_menu_row_does_nothing(
    cx: &mut TestAppContext,
) {
    // The row closed the menu on the first press, and the second acted on what lay under it.
    let (view, cx, _folder) = open(workbench(), cx);
    draw(&view, 1440., cx);
    cx.update(|window, cx| {
        view.update(cx, |workspace, cx| {
            let press = MenuPress::new(Menu::Region(RegionId::Sidebar), "region-menu-sidebar");
            workspace.toggle_menu(press, window, cx)
        })
    });
    draw(&view, 1440., cx);
    let row = format!("region-menu-view-{}", SidebarView::SourceControl.key());
    press(&view, &row, cx);
    draw(&view, 1440., cx);
    press_counted(&view, (BUTTON, 2), cx);
    draw(&view, 1440., cx);
    view.read_with(cx, |workspace, cx| {
        assert_eq!(
            workspace.settings(cx).layout.workbench.view,
            SidebarView::SourceControl
        );
        assert!(
            workspace.menu.open.is_none(),
            "the press under it opened nothing"
        );
    });
    press(&view, BUTTON, cx);
    draw(&view, 1440., cx);
    view.read_with(cx, |workspace, _| {
        assert!(workspace.menu.open.is_some(), "the next click counts")
    });
}

#[gpui::test]
fn regression_a_menu_whose_option_is_gone_closes(cx: &mut TestAppContext) {
    // An agent that stopped offering the option (or a session closed under it) left the menu open
    // but undrawn, so it came back by itself if the option did.
    let (view, cx, _folder) = open(workbench(), cx);
    draw(&view, 1440., cx);
    cx.update(|window, cx| {
        view.update(cx, |workspace, cx| {
            let menu = Menu::AgentOption {
                session: 0,
                option: "model".into(),
            };
            workspace.toggle_menu(MenuPress::new(menu, BUTTON), window, cx);
            assert!(workspace.menu.open.is_some(), "it opened");
        })
    });
    draw(&view, 1440., cx);
    draw(&view, 1440., cx);
    view.read_with(cx, |workspace, _| assert!(workspace.menu.open.is_none()));
}

#[gpui::test]
fn regression_a_tab_menu_closes_when_its_tab_does(cx: &mut TestAppContext) {
    // Closing the tab under it (Ctrl+W) left the menu open, and its Split opened the file again.
    let (view, cx, _folder) = open(workbench(), cx);
    draw(&view, 1440., cx);
    cx.update(|window, cx| {
        view.update(cx, |workspace, cx| {
            let menu = Menu::Tab {
                group: 0,
                path: "closed.rs".into(),
            };
            workspace.toggle_menu(MenuPress::new(menu, BUTTON), window, cx);
            assert!(workspace.menu.open.is_some(), "it opened");
        })
    });
    draw(&view, 1440., cx);
    draw(&view, 1440., cx);
    view.read_with(cx, |workspace, _| assert!(workspace.menu.open.is_none()));
}
