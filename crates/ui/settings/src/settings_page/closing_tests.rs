// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/27 00:13:36.772823
//+ Revised: 	2026/11/27 02:22:08.822062
// -----------------------------------------------------------------------------

//! Settings while Orin closes: its final save took a copy of them when the quit began, so a change
//! made after would show as made and be lost. Nothing changes them then; About's links open once.

use super::{FontSlot, focus_tests::opened};
use crate::shared::Shared;
use gpui::{Entity, Modifiers, MouseButton, MouseDownEvent, TestAppContext, point, px};
use orin_settings::SettingsSection;

fn close(shared: &Entity<Shared>, cx: &mut TestAppContext) {
    shared.update(cx, |shared, cx| {
        shared.closing = true;
        cx.notify();
    });
}

#[gpui::test]
fn regression_a_font_is_not_chosen_while_orin_closes(cx: &mut TestAppContext) {
    let (page, shared, cx) = opened(SettingsSection::Appearance, cx);
    close(&shared, cx);
    page.update(cx, |page, cx| {
        page.choose_font(FontSlot::Code, Some("Consolas".into()), cx)
    });
    shared.read_with(cx, |shared, _| {
        assert_eq!(shared.settings.appearance.code_font, None);
        assert!(shared.dirty.is_none(), "nothing to save");
    });
}

#[gpui::test]
fn regression_shortcuts_are_not_changed_while_orin_closes(cx: &mut TestAppContext) {
    let (page, shared, cx) = opened(SettingsSection::Keyboard, cx);
    close(&shared, cx);
    page.update(cx, |page, cx| {
        page.start_recording("show_files", cx);
        page.record(&gpui::Keystroke::parse("ctrl-alt-9").unwrap(), cx);
        page.reset_all_shortcuts(cx);
    });
    shared.read_with(cx, |shared, _| {
        assert!(shared.settings.keymap.overrides.is_empty());
        assert!(shared.dirty.is_none(), "nothing to save");
    });
}

#[gpui::test]
fn regression_the_second_press_of_a_double_click_opens_no_about_link(cx: &mut TestAppContext) {
    // Each press opened the page: two browser tabs.
    let (page, _shared, cx) = opened(SettingsSection::About, cx);
    cx.run_until_parked();
    let link = page.read_with(cx, |page, _| {
        page.controls.borrow()["about-license"].clone()
    });
    cx.simulate_event(MouseDownEvent {
        button: MouseButton::Left,
        position: point(px(link.x + link.width / 2.), px(link.y + link.height / 2.)),
        modifiers: Modifiers::none(),
        click_count: 2,
        first_mouse: false,
    });
    cx.run_until_parked();
    assert_eq!(cx.opened_url(), None);
}

/// Press the About link `id` once, with `click_count` presses so far.
fn press_link(
    page: &Entity<super::SettingsPage>,
    id: &str,
    cx: &mut gpui::VisualTestContext,
    clicks: usize,
) {
    let link = page.read_with(cx, |page, _| page.controls.borrow()[id].clone());
    cx.simulate_event(MouseDownEvent {
        button: MouseButton::Left,
        position: point(px(link.x + link.width / 2.), px(link.y + link.height / 2.)),
        modifiers: Modifiers::none(),
        click_count: clicks,
        first_mouse: false,
    });
    cx.run_until_parked();
}

#[gpui::test]
fn unit_a_single_press_opens_an_about_link(cx: &mut TestAppContext) {
    // The check that a double click's second press opens nothing means something only if the
    // first press opens the page.
    let (page, _shared, cx) = opened(SettingsSection::About, cx);
    cx.run_until_parked();
    press_link(&page, "about-license", cx, 1);
    assert!(cx.opened_url().is_some());
}

#[gpui::test]
fn regression_about_links_are_disabled_while_orin_closes(cx: &mut TestAppContext) {
    // They looked pressable, and pressed nothing.
    let (page, shared, cx) = opened(SettingsSection::About, cx);
    page.update(cx, |page, _| page.log_path = Some("orin.log".into()));
    close(&shared, cx);
    cx.run_until_parked();
    for id in ["about-license", "about-open-log"] {
        let enabled = page.read_with(cx, |page, _| page.controls.borrow()[id].enabled);
        assert!(!enabled, "{id}");
    }
}

#[gpui::test]
fn regression_a_theme_is_not_chosen_while_orin_closes(cx: &mut TestAppContext) {
    // A press in the frame the quit began reached the card, and the change came after the final
    // save's copy.
    let (page, shared, cx) = opened(SettingsSection::Appearance, cx);
    close(&shared, cx);
    page.update(cx, |page, cx| {
        page.choose_theme(orin_settings::Theme::Light, cx)
    });
    shared.read_with(cx, |shared, _| {
        assert_eq!(
            shared.settings.appearance.theme,
            orin_settings::Theme::default()
        );
        assert!(shared.dirty.is_none(), "nothing to save");
    });
}
