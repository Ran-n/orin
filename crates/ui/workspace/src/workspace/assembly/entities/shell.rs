/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/18 10:05:00.000000
+ Revised: 	2026/12/27 05:07:08.422275
*/

//! The window's own components: the update bar, the terminal and the settings page that hosts
//! the update and account sections, and the Orin account.

use crate::workspace::assembly::Base;
use crate::{
    agent_list::AccountsSection,
    orin_account::{AccountService, OrinAccount},
    orin_account_section::OrinAccountSection,
    settings_page::{PageParts, SettingsPage},
    terminal_panel::TerminalPanel,
    update_actions::{AutomaticChecks, UpdateBar, UpdatesSection},
    workspace::Workspace,
};
use gpui::{AppContext, Context, Entity};
use orin_update::target::release_target;
use std::ffi::OsString;

pub(super) fn update_bar(base: &Base, cx: &mut Context<Workspace>) -> Entity<UpdateBar> {
    cx.new(|_| {
        // A build from source has no release to check for.
        let automatic_checks = if base.test_driver || release_target().is_none() {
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

/// The Orin account. The test driver keeps its sign-in in memory, never in the user's store.
pub(super) fn orin_account(base: &Base, cx: &mut Context<Workspace>) -> Entity<OrinAccount> {
    let service = if base.test_driver {
        AccountService::for_test_driver()
    } else {
        AccountService::system()
    };
    cx.new(|cx| OrinAccount::new(base.shared.clone(), base.sender.clone(), service, cx))
}

/// The sections of Settings › Accounts: the Orin account's card and the agents'.
pub(super) struct Sections<'a> {
    pub orin_account: &'a Entity<OrinAccount>,
    pub accounts: &'a Entity<AccountsSection>,
}

/// The settings page, with the update and account sections it shows.
pub(super) fn settings_page(
    base: &Base,
    sections: Sections,
    update_bar: Entity<UpdateBar>,
    cx: &mut Context<Workspace>,
) -> Entity<SettingsPage> {
    let updates_section = cx.new(|cx| UpdatesSection::new(update_bar, cx));
    let account = sections.orin_account.clone();
    let controls = base.controls.clone();
    let orin_account = cx.new(|cx| OrinAccountSection::new(account, controls, cx));
    let parts = PageParts {
        orin_account: orin_account.into(),
        accounts: sections.accounts.clone().into(),
        updates: updates_section.into(),
        window_focus: base.focus.clone(),
        log_path: base.log_path.clone(),
    };
    cx.new(|cx| SettingsPage::new(base.shared.clone(), base.controls.clone(), parts, cx))
}
