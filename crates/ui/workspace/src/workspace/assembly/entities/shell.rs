// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 10:05:00.000000
//+ Revised: 	2026/11/18 20:57:19.962761
// -----------------------------------------------------------------------------

//! The window's own components: the update bar, the terminal and the settings page that hosts
//! the update and account sections.

use crate::workspace::assembly::Base;
use crate::{
    agent_list::AccountsSection,
    settings_page::{PageParts, SettingsPage},
    terminal_panel::TerminalPanel,
    update_actions::{AutomaticChecks, UpdateBar, UpdatesSection},
    workspace::Workspace,
};
use gpui::{AppContext, Context, Entity};
use std::ffi::OsString;

pub(super) fn update_bar(base: &Base, cx: &mut Context<Workspace>) -> Entity<UpdateBar> {
    cx.new(|_| {
        let automatic_checks = if base.test_driver {
            AutomaticChecks::Never
        } else {
            AutomaticChecks::AsSet
        };
        UpdateBar::new(
            automatic_checks,
            base.shared.clone(),
            base.controls.clone(),
            base.sender.clone(),
        )
    })
}

pub(super) fn terminal(
    base: &Base,
    tool_path: Option<OsString>,
    cx: &mut Context<Workspace>,
) -> Entity<TerminalPanel> {
    cx.new(|_| {
        TerminalPanel::new(
            base.shared.clone(),
            base.controls.clone(),
            base.sender.clone(),
            tool_path,
        )
    })
}

/// The settings page, with the update and account sections it shows.
pub(super) fn settings_page(
    base: &Base,
    accounts: &Entity<AccountsSection>,
    update_bar: Entity<UpdateBar>,
    cx: &mut Context<Workspace>,
) -> Entity<SettingsPage> {
    let updates_section = cx.new(|cx| UpdatesSection::new(update_bar, cx));
    let parts = PageParts {
        accounts: accounts.clone().into(),
        updates: updates_section.into(),
        window_focus: base.focus.clone(),
        log_path: base.log_path.clone(),
    };
    cx.new(|cx| SettingsPage::new(base.shared.clone(), base.controls.clone(), parts, cx))
}
