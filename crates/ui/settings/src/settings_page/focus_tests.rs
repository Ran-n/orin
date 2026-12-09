// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/23 17:17:22.276078
//+ Revised: 	2026/11/29 23:28:03.316187
// -----------------------------------------------------------------------------

//! The Settings page from the keyboard: Tab reaches its sections, cards and font rows, Enter and
//! Space choose, and the page keeps the keyboard when the control that had it goes away.

use super::{FontSlot, PageParts, SettingsPage};
use crate::{keymap, shared::Shared};
use gpui::{
    AppContext, Context, Entity, IntoElement, Keystroke, Modifiers, MouseButton, MouseDownEvent,
    Render, TestAppContext, VisualTestContext, Window, div, point, prelude::*, px, size,
};
use orin_settings::{LayoutKind, Page, SettingsSection, Theme, WorkspaceSettings};

/// A window that holds the page as the real one does, so it is no taller than the window.
struct Host(Entity<SettingsPage>);

impl Render for Host {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().flex().flex_col().child(self.0.clone())
    }
}

/// The page open on `section`, with the keyboard, in a window.
pub(super) fn opened(
    section: SettingsSection,
    cx: &mut TestAppContext,
) -> (Entity<SettingsPage>, Entity<Shared>, &mut VisualTestContext) {
    let settings = WorkspaceSettings {
        page: Some(Page::Settings(section)),
        ..WorkspaceSettings::default()
    };
    let shared = cx.new(|_| Shared::new(settings, None));
    let parts = PageParts {
        orin_account: cx.new(|_| gpui::Empty).into(),
        accounts: cx.new(|_| gpui::Empty).into(),
        updates: cx.new(|_| gpui::Empty).into(),
        window_focus: cx.update(|cx| cx.focus_handle()),
        log_path: None,
    };
    cx.update(|cx| keymap::apply(&Default::default(), cx));
    let controls = crate::controls::Controls::default();
    let model = shared.clone();
    let (host, cx) = cx.add_window_view(move |_, cx| {
        Host(cx.new(|cx| SettingsPage::new(model, controls, parts, cx)))
    });
    let page = host.read_with(cx, |host, _| host.0.clone());
    cx.update(|window, cx| window.focus(&page.read(cx).focus));
    cx.run_until_parked();
    (page, shared, cx)
}

/// How many tab stops the page is searched through.
const MOST_STOPS: usize = 40;

/// Press `key` on each tab stop in turn, from the page as it opened, until `done` holds; false
/// when no stop does it.
fn press_stops_until(
    (page, shared): (&Entity<SettingsPage>, &Entity<Shared>),
    key: &str,
    done: impl Fn(&WorkspaceSettings) -> bool,
    cx: &mut VisualTestContext,
) -> bool {
    let start = shared.read_with(cx, |shared, _| shared.settings.clone());
    (1..=MOST_STOPS).any(|stop| {
        shared.update(cx, |shared, cx| {
            shared.settings = start.clone();
            cx.notify();
        });
        cx.update(|window, cx| {
            page.update(cx, |page, cx| {
                page.font_names = Some(vec!["Only Font".into()]);
                page.font_picker = Some(FontSlot::Interface);
                cx.notify();
            });
            window.focus(&page.read(cx).focus);
        });
        cx.run_until_parked();
        for _ in 0..stop {
            cx.simulate_keystrokes("tab");
        }
        cx.simulate_keystrokes(key);
        cx.run_until_parked();
        shared.read_with(cx, |shared, _| done(&shared.settings))
    })
}

#[gpui::test]
fn regression_a_theme_card_is_chosen_from_the_keyboard(cx: &mut TestAppContext) {
    let (page, shared, cx) = opened(SettingsSection::Appearance, cx);
    let light = |settings: &WorkspaceSettings| settings.appearance.theme == Theme::Light;
    assert!(press_stops_until((&page, &shared), "space", light, cx));
}

#[gpui::test]
fn regression_a_layout_card_is_chosen_from_the_keyboard(cx: &mut TestAppContext) {
    let (page, shared, cx) = opened(SettingsSection::Layout, cx);
    let workbench = |settings: &WorkspaceSettings| settings.layout.kind == LayoutKind::Workbench;
    assert!(press_stops_until((&page, &shared), "enter", workbench, cx));
}

#[gpui::test]
fn regression_a_font_is_chosen_from_the_keyboard_and_the_page_keeps_it(cx: &mut TestAppContext) {
    // With the list closed, the row that had the keyboard was gone and no key worked.
    let (page, shared, cx) = opened(SettingsSection::Appearance, cx);
    let chosen = |settings: &WorkspaceSettings| {
        settings.appearance.interface_font.as_deref() == Some("Only Font")
    };
    assert!(press_stops_until((&page, &shared), "enter", chosen, cx));
    cx.update(|window, cx| assert!(page.read(cx).focus.is_focused(window)));
}

#[gpui::test]
fn regression_tab_leaves_the_keyboard_search_without_typing(cx: &mut TestAppContext) {
    let (page, _shared, cx) = opened(SettingsSection::Keyboard, cx);
    let search = page.read_with(cx, |page, _| page.keyboard.search.clone());
    cx.update(|window, cx| window.focus(&search.read(cx).focus));
    cx.simulate_keystrokes("tab");
    cx.update(|window, cx| {
        assert!(!search.read(cx).focus.is_focused(window));
        assert!(search.read(cx).buffer().text().is_empty());
    });
}

/// Open Appearance in a small window with a long font list, then tab `stops` times.
fn tabbed(
    stops: usize,
    cx: &mut TestAppContext,
) -> (Entity<SettingsPage>, Entity<Shared>, &mut VisualTestContext) {
    let (page, shared, cx) = opened(SettingsSection::Appearance, cx);
    cx.simulate_resize(size(px(700.), px(320.)));
    page.update(cx, |page, cx| {
        page.font_names = Some((0..30).map(|font| format!("Font {font:02}")).collect());
        page.font_picker = Some(FontSlot::Interface);
        cx.notify();
    });
    cx.run_until_parked();
    for _ in 0..stops {
        cx.simulate_keystrokes("tab");
    }
    cx.run_until_parked();
    (page, shared, cx)
}

#[gpui::test]
fn regression_tab_scrolls_the_page_and_the_font_list_to_the_control(cx: &mut TestAppContext) {
    let (page, _shared, cx) = tabbed(MOST_STOPS, cx);
    page.read_with(cx, |page, _| {
        assert!(page.scroll.offset().y < px(0.));
        assert!(page.font_scroll.offset().y < px(0.));
    });
    for _ in 0..MOST_STOPS {
        cx.simulate_keystrokes("shift-tab");
    }
    cx.run_until_parked();
    page.read_with(cx, |page, _| {
        assert_eq!(page.font_scroll.offset().y, px(0.));
    });
}

#[gpui::test]
fn component_another_section_and_another_font_list_start_at_the_top(cx: &mut TestAppContext) {
    let (page, shared, cx) = tabbed(MOST_STOPS, cx);
    page.update(cx, |page, cx| {
        page.toggle_font_picker(FontSlot::Code, cx);
        assert_eq!(page.font_scroll.offset().y, px(0.));
    });
    shared.update(cx, |shared, cx| {
        shared.settings.page = Some(Page::Settings(SettingsSection::Layout));
        cx.notify();
    });
    cx.run_until_parked();
    page.read_with(cx, |page, _| assert_eq!(page.scroll.offset().y, px(0.)));
}

#[gpui::test]
fn regression_a_double_click_on_reset_records_no_key(cx: &mut TestAppContext) {
    // Reset went with the first press, and the second one pressed the keys that took its place.
    let (page, shared, cx) = opened(SettingsSection::Keyboard, cx);
    let action = page.read_with(cx, |page, _| {
        let controls = page.controls.borrow();
        let shown = controls.keys().find_map(|id| id.strip_prefix("key-"));
        &*shown.expect("a shortcut on screen").to_owned().leak()
    });
    page.update(cx, |page, cx| {
        page.start_recording(action, cx);
        page.record(&Keystroke::parse("ctrl-alt-9").unwrap(), cx);
        assert_eq!(page.keyboard.recording, None, "recorded");
    });
    cx.run_until_parked();
    let reset = page.read_with(cx, |page, _| {
        page.controls.borrow()[format!("key-reset-{action}").as_str()].clone()
    });
    for click_count in 1..=2 {
        cx.simulate_event(MouseDownEvent {
            button: MouseButton::Left,
            position: point(
                px(reset.x + reset.width / 2.),
                px(reset.y + reset.height / 2.),
            ),
            modifiers: Modifiers::none(),
            click_count,
            first_mouse: false,
        });
        cx.run_until_parked();
    }
    let reset = shared.read_with(cx, |shared, _| shared.settings.keymap.overrides.is_empty());
    assert!(reset, "the first press resets");
    page.read_with(cx, |page, _| assert_eq!(page.keyboard.recording, None));
}

#[gpui::test]
fn regression_the_cards_draw_while_orin_closes(cx: &mut TestAppContext) {
    // A dimmed card set its hover twice, and GPUI ended Orin at its first frame of quitting.
    for section in [SettingsSection::Appearance, SettingsSection::Layout] {
        let (_, shared, cx) = opened(section, cx);
        shared.update(cx, |shared, cx| {
            shared.closing = true;
            cx.notify();
        });
        cx.update(|window, cx| {
            window.refresh();
            window.draw(cx).clear();
        });
    }
}
