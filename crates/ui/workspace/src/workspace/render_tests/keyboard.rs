// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/23 17:22:36.112392
//+ Revised: 	2026/11/26 07:06:48.386986
// -----------------------------------------------------------------------------

//! The keyboard: shortcuts work from the first frame and after what had the keyboard is gone,
//! pages let go of it, menus are worked with the arrow keys, and an asked-for terminal is drawn.

use super::{draw, edit, has, open, workbench};
use crate::{
    keymap,
    menus::{Menu, MenuPress},
    shared::SharedAccess,
    workspace::Workspace,
};
use gpui::{Entity, TestAppContext, VisualTestContext};
use orin_settings::{Page, RegionId, SettingsSection, SidebarView};

fn terminal_open(view: &Entity<Workspace>, cx: &mut VisualTestContext) -> bool {
    view.read_with(cx, |workspace, cx| {
        workspace.settings(cx).layout.terminal_open
    })
}

/// Workbench with Orin's shortcuts bound, drawn once.
fn with_keys(cx: &mut TestAppContext) -> (Entity<Workspace>, &mut VisualTestContext) {
    cx.update(|cx| keymap::apply(&Default::default(), cx));
    let (view, cx, _store) = open(workbench(), cx);
    draw(&view, 1440., cx);
    (view, cx)
}

#[gpui::test]
fn regression_shortcuts_work_from_the_first_frame(cx: &mut TestAppContext) {
    let (view, cx) = with_keys(cx);
    cx.simulate_keystrokes("ctrl-`");
    assert!(terminal_open(&view, cx));
}

#[gpui::test]
fn regression_shortcuts_work_after_what_had_the_keyboard_is_gone(cx: &mut TestAppContext) {
    let (view, cx) = with_keys(cx);
    cx.simulate_keystrokes("ctrl-`");
    draw(&view, 1440., cx);
    cx.simulate_keystrokes("ctrl-`");
    draw(&view, 1440., cx);
    assert!(!terminal_open(&view, cx), "closed with the key");
    cx.simulate_keystrokes("ctrl-`");
    assert!(terminal_open(&view, cx), "and opened again");
}

#[gpui::test]
fn regression_a_page_that_goes_hands_the_keyboard_back(cx: &mut TestAppContext) {
    let (view, cx) = with_keys(cx);
    cx.update(|window, cx| {
        view.update(cx, |workspace, cx| {
            workspace.open_settings(SettingsSection::Keyboard, window, cx);
            let search = workspace.settings_page.read(cx).keyboard.search.clone();
            window.focus(&search.read(cx).focus);
        })
    });
    draw(&view, 1440., cx);
    // The page goes without anything moving the keyboard: its search field is no longer drawn.
    edit(&view, cx, |settings| settings.page = None);
    draw(&view, 1440., cx);
    cx.simulate_keystrokes("ctrl-`");
    assert!(terminal_open(&view, cx));
}

#[gpui::test]
fn component_settings_keeps_the_keyboard_when_the_control_that_had_it_goes(
    cx: &mut TestAppContext,
) {
    let (view, cx) = with_keys(cx);
    cx.update(|window, cx| {
        view.update(cx, |workspace, cx| {
            workspace.open_settings(SettingsSection::Keyboard, window, cx);
            let search = workspace.settings_page.read(cx).keyboard.search.clone();
            window.focus(&search.read(cx).focus);
        })
    });
    draw(&view, 1440., cx);
    // Another section takes the search field's place.
    edit(&view, cx, |settings| {
        settings.page = Some(Page::Settings(SettingsSection::Appearance))
    });
    draw(&view, 1440., cx);
    let focused = cx.update(|window, cx| window.focused(cx));
    let page = view.read_with(cx, |workspace, cx| {
        workspace.settings_page.read(cx).focus.clone()
    });
    assert_eq!(focused, Some(page.clone()));
    // The window's own listener alone leaves it to the page too.
    cx.update(|window, cx| {
        view.update(cx, |workspace, cx| {
            window.blur();
            workspace.take_lost_keyboard(window, cx);
        });
        assert_eq!(window.focused(cx), Some(page));
    });
    cx.simulate_keystrokes("escape");
    view.read_with(cx, |workspace, cx| {
        let page = workspace.settings(cx).page;
        assert_eq!(page, Some(Page::Welcome), "Escape closes it");
    });
}

#[gpui::test]
fn regression_leaving_settings_any_way_stops_recording_a_key(cx: &mut TestAppContext) {
    let (view, cx) = with_keys(cx);
    let record = |cx: &mut VisualTestContext| {
        cx.update(|window, cx| {
            view.update(cx, |workspace, cx| {
                workspace.open_settings(SettingsSection::Keyboard, window, cx);
                workspace
                    .settings_page
                    .update(cx, |page, cx| page.start_recording("toggle_terminal", cx));
            })
        });
    };
    let recording = |cx: &mut VisualTestContext| {
        view.read_with(cx, |workspace, cx| {
            workspace.settings_page.read(cx).keyboard.recording
        })
    };
    record(cx);
    cx.update(|window, cx| view.update(cx, |workspace, cx| workspace.toggle_terminal(window, cx)));
    assert_eq!(recording(cx), None, "a region toggled over it");
    record(cx);
    view.update(cx, |workspace, cx| drop(workspace.detach_project(cx)));
    assert_eq!(recording(cx), None, "the folder closed under it");
}

#[gpui::test]
fn regression_an_asked_for_terminal_is_drawn_on_a_narrow_window(cx: &mut TestAppContext) {
    let (view, cx) = with_keys(cx);
    draw(&view, 1000., cx);
    cx.simulate_keystrokes("ctrl-`");
    let ids = draw(&view, 1000., cx);
    assert!(has(&ids, "region-terminal"), "the others step aside");
    cx.simulate_keystrokes("ctrl-`");
    assert!(!terminal_open(&view, cx));
    edit(&view, cx, |settings| settings.layout.terminal_open = true);
    view.update(cx, |workspace, cx| {
        workspace.show_view(SidebarView::Explorer, cx)
    });
    let ids = draw(&view, 1000., cx);
    assert!(!has(&ids, "region-terminal"), "no longer asked for");
    cx.simulate_keystrokes("ctrl-`");
    assert!(
        has(&draw(&view, 1000., cx), "region-terminal"),
        "asked again"
    );
}

fn sidebar_menu(view: &Entity<Workspace>, cx: &mut VisualTestContext) {
    cx.update(|window, cx| {
        view.update(cx, |workspace, cx| {
            let press = MenuPress::new(Menu::Region(RegionId::Sidebar), "region-menu-sidebar");
            workspace.toggle_menu(press, window, cx)
        })
    });
    draw(view, 1440., cx);
}

#[gpui::test]
fn regression_a_menu_is_worked_with_the_arrow_keys(cx: &mut TestAppContext) {
    let (view, cx) = with_keys(cx);
    sidebar_menu(&view, cx);
    cx.simulate_keystrokes("down down enter");
    view.read_with(cx, |workspace, cx| {
        assert!(workspace.menu.open.is_none(), "choosing closes it");
        let shown = workspace.settings(cx).layout.workbench.view;
        assert_eq!(shown, SidebarView::SourceControl, "the second view");
    });
}

#[gpui::test]
fn regression_a_closed_menu_gives_the_keyboard_back(cx: &mut TestAppContext) {
    let (view, cx) = with_keys(cx);
    let field = cx.update(|window, cx| {
        view.update(cx, |workspace, cx| {
            workspace.open_settings(SettingsSection::Keyboard, window, cx);
            let search = workspace.settings_page.read(cx).keyboard.search.clone();
            search.read(cx).focus.clone()
        })
    });
    draw(&view, 1440., cx);
    cx.update(|window, _| window.focus(&field));
    cx.update(|window, cx| {
        view.update(cx, |workspace, cx| {
            let press = MenuPress::new(Menu::Account, "open-accounts");
            workspace.toggle_menu(press, window, cx)
        })
    });
    draw(&view, 1440., cx);
    cx.simulate_keystrokes("escape");
    cx.update(|window, cx| {
        assert!(view.read(cx).menu.open.is_none());
        assert_eq!(window.focused(cx), Some(field));
    });
}
