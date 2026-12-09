/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/17 12:23:29.410750
+ Revised: 	2026/12/02 16:35:30.188018
*/

//! The Settings page as a component: opening and closing it (and telling the window), and the
//! edits it shares with the keyboard. Accounts and Updates are other components' views.

use super::{PageParts, SettingsPage, SettingsPageEvent};
use crate::shared::{Shared, SharedAccess};
use gpui::{AppContext, Entity, ParentElement, Styled, TestAppContext, VisualTestContext};
use orin_settings::{
    Appearance, Layout, Page, RegionId, ReviewTab, SettingsSection, TerminalDock, WorkspaceSettings,
};
use std::{cell::RefCell, rc::Rc};

pub(super) fn page(cx: &mut TestAppContext) -> (Entity<SettingsPage>, Entity<Shared>) {
    page_with(WorkspaceSettings::default(), cx)
}

/// The page made over `settings`.
pub(super) fn page_with(
    settings: WorkspaceSettings,
    cx: &mut TestAppContext,
) -> (Entity<SettingsPage>, Entity<Shared>) {
    let shared = cx.new(|_| Shared::new(settings, None));
    let controls = crate::controls::Controls::default();
    let window_focus = cx.update(|cx| cx.focus_handle());
    let parts = PageParts {
        orin_account: cx.new(|_| gpui::Empty).into(),
        accounts: cx.new(|_| gpui::Empty).into(),
        updates: cx.new(|_| gpui::Empty).into(),
        window_focus,
        log_path: None,
    };
    let page = cx.new(|cx| SettingsPage::new(shared.clone(), controls, parts, cx));
    (page, shared)
}

fn window(cx: &mut TestAppContext) -> &mut VisualTestContext {
    cx.add_window_view(|_, _| gpui::Empty).1
}

#[gpui::test]
fn component_opening_shows_the_section_and_closing_forgets_the_picker(cx: &mut TestAppContext) {
    let (page, shared) = page(cx);
    shared.update(cx, |shared, _| shared.folder_open = true);
    window(cx).update(|window, cx| {
        page.update(cx, |page, cx| {
            page.open(SettingsSection::Layout, window, cx);
            assert!(page.is_open(cx));
            page.font_picker = Some(super::FontSlot::Interface);
            page.close(window, cx);
            assert!(!page.is_open(cx));
            assert!(page.font_picker.is_none());
        })
    });
    shared.read_with(cx, |shared, _| {
        assert_eq!(shared.settings.page, None);
        assert!(shared.dirty.is_some(), "opening and closing are remembered");
    });
}

#[gpui::test]
fn component_closing_leaves_another_page_alone(cx: &mut TestAppContext) {
    let (page, shared) = page(cx);
    shared.update(cx, |shared, _| shared.settings.page = Some(Page::Welcome));
    window(cx).update(|window, cx| page.update(cx, |page, cx| page.close(window, cx)));
    shared.read_with(cx, |shared, _| {
        assert_eq!(shared.settings.page, Some(Page::Welcome));
        assert!(shared.dirty.is_none());
    });
}

#[gpui::test]
fn component_text_size_edits_are_saved_only_when_they_change_something(cx: &mut TestAppContext) {
    let (page, shared) = page(cx);
    page.update(cx, |page, cx| page.default_text_size(cx));
    shared.read_with(cx, |shared, _| {
        assert!(shared.dirty.is_none(), "already the default")
    });
    page.update(cx, |page, cx| page.step_text_size(1., cx));
    shared.read_with(cx, |shared, _| {
        assert!(shared.settings.appearance.text_size > Appearance::DEFAULT_TEXT_SIZE);
        assert!(shared.dirty.is_some());
    });
}

#[gpui::test]
fn component_a_hidden_region_is_shown_again(cx: &mut TestAppContext) {
    let (page, shared) = page(cx);
    shared.update(cx, |shared, _| {
        shared.settings.layout.supervisor.agents.visible = false
    });
    page.update(cx, |page, cx| {
        page.show_region(RegionId::Agents, cx);
        page.show_region(RegionId::Terminal, cx);
    });
    shared.read_with(cx, |shared, _| {
        assert!(shared.settings.layout.supervisor.agents.visible);
        assert!(shared.settings.layout.terminal_open);
    });
}

#[gpui::test]
fn component_opening_a_section_tells_the_window(cx: &mut TestAppContext) {
    let (page, _shared) = page(cx);
    let opened = Rc::new(RefCell::new(Vec::new()));
    let seen = opened.clone();
    cx.update(|cx| {
        cx.subscribe(&page, move |_, event: &SettingsPageEvent, _| {
            seen.borrow_mut().push(event.clone())
        })
        .detach()
    });
    window(cx).update(|window, cx| {
        page.update(cx, |page, cx| {
            page.open(SettingsSection::Accounts, window, cx)
        })
    });
    assert_eq!(
        *opened.borrow(),
        [SettingsPageEvent::Opened(SettingsSection::Accounts)]
    );
}

#[gpui::test]
fn component_the_terminal_dock_is_chosen_and_reset_with_the_layout(cx: &mut TestAppContext) {
    let (page, shared) = page(cx);
    page.update(cx, |page, cx| {
        page.choose_terminal_dock(TerminalDock::Bottom, cx)
    });
    shared.read_with(cx, |shared, _| {
        assert_eq!(
            shared.settings.layout.supervisor.terminal_dock,
            TerminalDock::Bottom
        );
        assert!(shared.dirty.is_some());
    });
    shared.update(cx, |shared, _| {
        shared.settings.layout.supervisor.agents.visible = false
    });
    page.update(cx, |page, cx| page.reset_layout(cx));
    shared.read_with(cx, |shared, _| {
        assert_eq!(shared.settings.layout, Layout::default())
    });
}

#[gpui::test]
fn component_showing_a_review_tab_brings_the_review_back(cx: &mut TestAppContext) {
    let (page, shared) = page(cx);
    shared.update(cx, |shared, _| {
        let supervisor = &mut shared.settings.layout.supervisor;
        supervisor.pane.review.visible = false;
        supervisor.pane.review_wide = true;
    });
    page.update(cx, |page, cx| page.show_review_tab(ReviewTab::Changes, cx));
    shared.read_with(cx, |shared, _| {
        let supervisor = &shared.settings.layout.supervisor;
        assert!(supervisor.pane.review.visible && supervisor.pane.review_wide);
        assert_eq!(supervisor.pane.review_tab, ReviewTab::Changes);
    });
    page.update(cx, |page, cx| page.show_region(RegionId::Conversation, cx));
    shared.read_with(cx, |shared, _| {
        assert!(!shared.settings.layout.supervisor.pane.review_wide)
    });
}

#[test]
fn unit_about_names_the_license_and_version_the_license_file_states() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .find(|folder| folder.join("LICENSE").is_file())
        .expect("the repository's LICENSE file");
    let text = std::fs::read_to_string(root.join("LICENSE")).expect("readable LICENSE");
    let mut lines = text.lines();
    let name = lines.next().expect("the license's name").trim();
    let version = lines.next().expect("the license's version").trim();
    let version = version.strip_prefix("Version ").expect("a version line");
    assert_eq!(super::about::LICENSE_NAME, format!("{name} v{version}"));
}

#[gpui::test]
fn component_about_page_shows_the_license_with_its_version(cx: &mut TestAppContext) {
    let (page, _shared) = page(cx);
    let sections =
        window(cx).update(|_, cx| page.update(cx, |page, cx| page.about_settings(cx).len()));
    assert!(sections > 0, "the About page builds its settings");
    assert_eq!(super::about::LICENSE_NAME, "PayBack License (PBL) v2.0");
    assert_eq!(
        super::about::license_description(),
        "Orin is released under the PayBack License (PBL) v2.0. The open-source libraries it is built \
         with keep their own licenses; the lock file lists each one."
    );
}

#[gpui::test]
fn component_open_log_folder_shows_the_log(cx: &mut TestAppContext) {
    let log = std::path::PathBuf::from("/logs/orin.log");
    let (page, _shared) = page(cx);
    let (_, cx) = cx.add_window_view(|_, _| gpui::Empty);
    cx.update(|window, cx| {
        crate::folders::testing::install(Ok(None), cx);
        page.update(cx, |page, cx| {
            page.log_path = Some(log.clone());
            page.open(SettingsSection::About, window, cx);
        });
    });
    cx.draw(
        gpui::Point::default(),
        gpui::size(gpui::px(900.), gpui::px(900.)),
        |_, _| gpui::div().size_full().child(page.clone()),
    );
    let button = page.read_with(cx, |page, _| {
        page.controls.borrow()["about-open-log"].clone()
    });
    let middle = gpui::point(
        gpui::px(button.x + button.width / 2.),
        gpui::px(button.y + button.height / 2.),
    );
    cx.simulate_click(middle, gpui::Modifiers::default());
    assert_eq!(
        cx.update(|_, cx| crate::folders::testing::all_shown(cx)),
        [log]
    );
}

#[gpui::test]
fn regression_the_font_list_is_read_off_the_page_and_says_so_meanwhile(cx: &mut TestAppContext) {
    // The installed fonts were read inside the click that opened the picker.
    let (page, _shared) = page(cx);
    window(cx).update(|window, cx| {
        page.update(cx, |page, cx| {
            page.open(SettingsSection::Appearance, window, cx);
            page.toggle_font_picker(super::FontSlot::Interface, cx);
            assert!(page.font_names.is_none() && page.fonts_listing);
            // The chosen font was called "not available" until the list had been read.
            assert_eq!(page.missing_font(Some("No Such Font")), None);
        })
    });
    cx.run_until_parked();
    page.read_with(cx, |page, _| {
        assert!(page.font_names.is_some() && !page.fonts_listing);
        assert!(page.missing_font(Some("No Such Font")).is_some());
    });
}

#[test]
fn regression_a_chosen_font_the_list_leaves_out_is_not_said_to_be_missing() {
    // The list leaves out fonts GPUI names whether or not they are installed, so one of those
    // chosen elsewhere was called "not installed" though it may well be.
    let label = super::font_picker::missing_font_label(Some("Noto Sans"), &["Arial".to_owned()]);
    assert_eq!(label.as_deref(), Some("Noto Sans (not available)"));
}
