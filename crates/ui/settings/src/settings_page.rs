/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/12 09:16:12.029537
+ Revised: 	2026/12/27 04:09:31.885810
*/

//! The Settings page: appearance (theme, fonts, text size), agent accounts, layout, keyboard
//! shortcuts, about, and updates.
//!
//! It takes the place of the regions while open, like a settings tab, and every choice applies
//! and is saved at once; there is nothing to confirm. Each section has a module of its own. It is
//! a component of its own: it edits the shared settings, and shows Accounts and Updates as views
//! the window gives it (the agents and the update checks own them).

mod about;
mod agents;
#[cfg(all(test, feature = "test-support"))]
mod agents_tests;
mod appearance;
#[cfg(all(test, feature = "test-support"))]
mod closing_tests;
mod content;
#[cfg(all(test, feature = "test-support"))]
mod focus_tests;
mod font_picker;
mod fonts;
mod keyboard;
mod keyboard_actions;
mod keyboard_row;
mod keyboard_state;
#[cfg(all(test, feature = "test-support"))]
mod keyboard_tests;
mod language;
#[cfg(all(test, feature = "test-support"))]
mod language_tests;
#[cfg(all(test, feature = "test-support"))]
mod launch_tests;
mod layout;
mod layout_card;
mod navigation;
mod selection;
#[cfg(all(test, feature = "test-support"))]
mod tests;
mod theme_card;

pub use fonts::FontSlot;
pub use keyboard_state::{Pressed, Refusal, pressed};

use keyboard_state::KeyboardState;

use super::{
    controls::Controls,
    shared::{Shared, SharedAccess},
};
use gpui::{
    AnyView, App, Context, Entity, EventEmitter, FocusHandle, Point, ScrollHandle, Subscription,
    Window,
};
use orin_settings::{Page, SettingsSection};
use std::path::PathBuf;

/// The sections other components draw, and where focus returns.
pub struct PageParts {
    /// Settings › Accounts' Orin account card, drawn by the account, above the agents'.
    pub orin_account: AnyView,
    /// Settings › Accounts, drawn by the agents.
    pub accounts: AnyView,
    /// Settings › Updates, drawn by the update checks.
    pub updates: AnyView,
    /// Where keyboard focus returns once the page closes.
    pub window_focus: FocusHandle,
    /// The file this run logs to, which Settings › About offers to show; none when it has none.
    pub log_path: Option<PathBuf>,
}

/// What the page tells the window.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SettingsPageEvent {
    /// `section` was opened (Accounts then checks the sign-ins once).
    Opened(SettingsSection),
}

pub struct SettingsPage {
    shared: Entity<Shared>,
    controls: Controls,
    orin_account: AnyView,
    accounts: AnyView,
    updates: AnyView,
    window_focus: FocusHandle,
    log_path: Option<PathBuf>,
    /// Focus for the page, so Escape closes it.
    pub focus: FocusHandle,
    /// The font picker open on the page, if any.
    pub font_picker: Option<FontSlot>,
    /// Installed font families, listed the first time a picker opens.
    pub font_names: Option<Vec<String>>,
    /// The installed fonts are being read on the background executor.
    pub fonts_listing: bool,
    /// The list of languages is open.
    pub(crate) languages_open: bool,
    /// Settings › Keyboard's search, recording and questions.
    pub keyboard: KeyboardState,
    /// Settings › Agents › Launch's fields.
    pub launch: agents::launch_fields::LaunchFields,
    /// The section last shown, to notice the page leaving it.
    shown: Option<SettingsSection>,
    /// How far the open section is scrolled.
    scroll: ScrollHandle,
    /// How far the open font list is scrolled.
    font_scroll: ScrollHandle,
    /// Listens for the keyboard going nowhere, from the page's first drawing.
    focus_lost: Option<Subscription>,
}

impl EventEmitter<SettingsPageEvent> for SettingsPage {}

impl SharedAccess for SettingsPage {
    fn shared(&self) -> &Entity<Shared> {
        &self.shared
    }
}

impl SettingsPage {
    pub fn new(
        shared: Entity<Shared>,
        controls: Controls,
        parts: PageParts,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.observe(&shared, |page, _, cx| page.shared_changed(cx))
            .detach();
        let shown = shared.read(cx).settings.settings_section();
        Self {
            keyboard: new_keyboard_state(&shared, controls.clone(), cx),
            launch: agents::launch_fields::LaunchFields::new(&shared, &controls, cx),
            shared,
            controls,
            orin_account: parts.orin_account,
            accounts: parts.accounts,
            updates: parts.updates,
            window_focus: parts.window_focus,
            log_path: parts.log_path,
            focus: cx.focus_handle(),
            font_picker: None,
            font_names: None,
            fonts_listing: false,
            languages_open: false,
            shown,
            scroll: ScrollHandle::new(),
            font_scroll: ScrollHandle::new(),
            focus_lost: None,
        }
    }

    /// Draw the settings again. Another section, or another page, also ends what this one was in
    /// the middle of: a row left recording would keep taking every key press of the window.
    fn shared_changed(&mut self, cx: &mut Context<Self>) {
        let shown = self.settings(cx).settings_section();
        if shown != self.shown {
            self.shown = shown;
            self.scroll.set_offset(Point::default());
            self.close_lists();
            self.keyboard.settle();
        }
        cx.notify();
    }

    fn close_lists(&mut self) {
        self.font_picker = None;
        self.languages_open = false;
    }

    /// The control that had the keyboard is gone (a list that closed, a question answered): the
    /// page takes it, so Escape and Tab keep working.
    fn keep_keyboard(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.focus_lost.is_none() {
            self.focus_lost = Some(cx.on_focus_lost(window, |page, window, cx| {
                if page.is_open(cx) {
                    window.focus(&page.focus);
                }
            }));
        }
    }

    /// Show `section`, with the keyboard on the page, and tell the window.
    pub fn open(&mut self, section: SettingsSection, window: &mut Window, cx: &mut Context<Self>) {
        self.edit_settings(cx, |settings| settings.page = Some(Page::Settings(section)));
        self.close_lists();
        self.keyboard.settle();
        window.focus(&self.focus);
        cx.emit(SettingsPageEvent::Opened(section));
        self.changed(cx);
    }

    /// Go back to the regions, or to Welcome while no folder is open.
    pub fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.is_open(cx) {
            self.close_page(cx);
            self.close_lists();
            self.keyboard.settle();
            window.focus(&self.window_focus);
            self.changed(cx);
        }
    }

    pub fn is_open(&self, cx: &App) -> bool {
        matches!(self.settings(cx).page, Some(Page::Settings(_)))
    }
}

/// The Keyboard section's state, its search box holding the search the last run left.
fn new_keyboard_state(
    shared: &Entity<Shared>,
    controls: Controls,
    cx: &mut Context<SettingsPage>,
) -> KeyboardState {
    let search = shared.read(cx).settings.keyboard_search.clone();
    KeyboardState::new(controls, &search, cx)
}

pub use crate::widgets::setting;
