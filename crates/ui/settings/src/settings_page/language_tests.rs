/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 03:23:04.920259
+ Revised: 	2026/12/27 04:09:20.083696
*/

//! Changing the language: what a choice changes, and what closes the list.

use super::{SettingsPage, focus_tests::opened, tests::page};
use crate::CloseSettings;
use gpui::{Entity, Modifiers, TestAppContext, VisualTestContext, point, px};
use orin_i18n::{Language, current, within};
use orin_settings::SettingsSection;

#[gpui::test]
fn component_a_language_chosen_is_used_at_once_remembered_and_closes_the_list(
    cx: &mut TestAppContext,
) {
    within(Language::English, || {
        let (page, shared, cx) = opened(SettingsSection::Appearance, cx);
        page.update(cx, |page, cx| {
            page.languages_open = true;
            page.choose_language(Language::Galician, cx);
        });
        assert_eq!(current(), Language::Galician);
        page.read_with(cx, |page, _| assert!(!page.languages_open));
        shared.read_with(cx, |shared, _| {
            assert_eq!(shared.settings.language, Some(Language::Galician));
            assert!(shared.dirty.is_some(), "saved");
        });
    });
}

#[gpui::test]
fn component_a_language_chosen_as_orin_closes_changes_nothing(cx: &mut TestAppContext) {
    within(Language::English, || {
        let (page, shared) = page(cx);
        shared.update(cx, |shared, _| shared.closing = true);
        page.update(cx, |page, cx| page.choose_language(Language::Galician, cx));
        assert_eq!(current(), Language::English);
        shared.read_with(cx, |shared, _| assert_eq!(shared.settings.language, None));
    });
}

#[gpui::test]
fn component_escape_closes_the_list_and_then_the_page(cx: &mut TestAppContext) {
    let (page, shared, cx) = opened(SettingsSection::Appearance, cx);
    shared.update(cx, |shared, _| shared.folder_open = true);
    page.update(cx, |page, cx| {
        page.languages_open = true;
        cx.notify();
    });
    cx.run_until_parked();
    cx.dispatch_action(CloseSettings);
    page.read_with(cx, |page, cx| {
        assert!(!page.languages_open);
        assert!(page.is_open(cx), "only the list");
    });
    cx.dispatch_action(CloseSettings);
    page.read_with(cx, |page, cx| assert!(!page.is_open(cx)));
}

/// Press the language's button, or `beside` logical pixels to the right of its middle.
fn press(page: &Entity<SettingsPage>, beside: f32, cx: &mut VisualTestContext) {
    let button = page.read_with(cx, |page, _| {
        page.controls.borrow()["language-toggle"].clone()
    });
    let x = button.x + button.width / 2. + beside;
    let at = point(px(x), px(button.y + button.height / 2.));
    cx.simulate_click(at, Modifiers::none());
    cx.run_until_parked();
}

fn is_listed(page: &Entity<SettingsPage>, cx: &VisualTestContext) -> bool {
    page.read_with(cx, |page, _| page.languages_open)
}

#[gpui::test]
fn component_the_button_opens_the_list_and_closes_it(cx: &mut TestAppContext) {
    let (page, _shared, cx) = opened(SettingsSection::Appearance, cx);
    press(&page, 0., cx);
    assert!(is_listed(&page, cx));
    press(&page, 0., cx);
    assert!(!is_listed(&page, cx), "not closed and opened again");
}

#[gpui::test]
fn component_a_press_outside_closes_the_list_alone(cx: &mut TestAppContext) {
    let (page, _shared, cx) = opened(SettingsSection::Appearance, cx);
    press(&page, 0., cx);
    assert!(is_listed(&page, cx));
    press(&page, 400., cx);
    assert!(!is_listed(&page, cx));
    page.read_with(cx, |page, cx| assert!(page.is_open(cx)));
}

#[gpui::test]
fn component_empty_fields_follow_the_language(cx: &mut TestAppContext) {
    within(Language::English, || {
        let (page, _shared, cx) = opened(SettingsSection::Appearance, cx);
        let shown = |cx: &VisualTestContext| {
            page.read_with(cx, |page, cx| {
                let program = page.launch.agents[0].wrapper.read(cx).placeholder;
                (page.keyboard.search.read(cx).placeholder, program)
            })
        };
        assert_eq!(shown(cx), ("Search shortcuts", "Program path"));
        page.update(cx, |page, cx| page.choose_language(Language::Galician, cx));
        cx.run_until_parked();
        assert_eq!(shown(cx), ("Buscar atallos", "Ruta do programa"));
    });
}
