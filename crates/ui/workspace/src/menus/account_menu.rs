// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 12:25:44.231219
//+ Revised: 	2026/11/18 13:04:33.184104
// -----------------------------------------------------------------------------

//! The account menu: Orin's own (future) account, and each agent's sign-in.

use super::entry::{Entry, Item};
use crate::shared::SharedAccess;
use crate::{agent_list::provider_id, assets::Icon, controls::icon, theme, workspace::Workspace};
use gpui::{AnyElement, App, Context, Div, FontWeight, Window, div, prelude::*, px, rgb};
use orin_agents::{Provider, accounts::SignIn};
use orin_settings::SettingsSection;

const AVATAR_SIZE: f32 = 32.0;
const PROFILE_LINE_GAP: f32 = 2.0;
const SYNC_UNAVAILABLE: &str =
    "Settings Sync needs an Orin account service, which doesn't exist yet";

fn open_accounts(view: &mut Workspace, window: &mut Window, cx: &mut Context<Workspace>) {
    view.open_settings(SettingsSection::Accounts, window, cx)
}

/// Who is signed in to Orin: nobody, until Orin has accounts.
fn profile() -> AnyElement {
    theme::row()
        .gap_3()
        .px_2()
        .py_2()
        .child(avatar())
        .child(profile_lines())
        .into_any_element()
}

fn avatar() -> Div {
    let colors = theme::colors();
    div()
        .size(theme::scaled(AVATAR_SIZE))
        .flex_shrink_0()
        .rounded_full()
        .bg(rgb(colors.active))
        .flex()
        .items_center()
        .justify_center()
        .child(icon(Icon::Account, colors.soft_text))
}

fn profile_lines() -> Div {
    let colors = theme::colors();
    let name = div()
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(rgb(colors.text))
        .child("Not signed in");
    let note = div()
        .text_color(rgb(colors.muted))
        .child("Orin accounts are coming later");
    theme::column()
        .gap(px(PROFILE_LINE_GAP))
        .child(name)
        .child(note)
}

/// Signing in to sync settings: shown, but unavailable until Orin has an account service.
fn sync_item() -> Item {
    Item::new(
        "account-menu-sync",
        "Sign in to sync settings…",
        |_, _, _| {},
    )
    .detail(Some("Coming later"))
    .enabled(false)
    .tooltip(Some(SYNC_UNAVAILABLE))
}

impl Workspace {
    /// Like VS Code's accounts menu. Orin has no account service, so signing in is shown but
    /// unavailable; the agents' own sign-ins are listed below it.
    pub(super) fn account_entries(&self, cx: &App) -> Vec<Entry> {
        let mut entries = vec![
            Entry::Custom(profile()),
            Entry::Separator,
            Entry::Item(sync_item()),
            Entry::Separator,
            Entry::Label("Agents".into()),
        ];
        entries.extend(
            Provider::ALL
                .into_iter()
                .map(|provider| self.agent_account(provider, cx)),
        );
        entries.extend([Entry::Separator, Entry::Item(self.manage_item(cx))]);
        entries
    }

    /// Opens the Accounts settings to manage the agents' sign-ins.
    fn manage_item(&self, cx: &App) -> Item {
        Item::new(
            "account-menu-manage",
            "Manage agent accounts…",
            open_accounts,
        )
        .enabled(!self.closing(cx))
    }

    /// One agent's sign-in at a glance; choosing it opens the Accounts settings.
    fn agent_account(&self, provider: Provider, cx: &App) -> Entry {
        let (dot, detail) = self.account_summary(provider, cx);
        let id = format!("account-menu-agent-{}", provider_id(provider));
        let item = Item::new(id, provider.label(), open_accounts)
            .detail(Some(detail))
            .dot(dot)
            .enabled(!self.closing(cx));
        Entry::Item(item)
    }

    /// A status colour and a few words for `provider`'s sign-in.
    pub fn account_summary(&self, provider: Provider, cx: &App) -> (u32, String) {
        let colors = theme::colors();
        let list = self.agent_list.read(cx);
        match list.account(provider).map(|account| &account.sign_in) {
            None if list.accounts_checking => (colors.faint, "Checking…".into()),
            None => (colors.faint, "Not checked".into()),
            Some(SignIn::SignedIn(detail)) => (
                colors.accent,
                detail.clone().unwrap_or_else(|| "Signed in".into()),
            ),
            Some(SignIn::SignedOut) => (colors.warning, "Not signed in".into()),
            Some(SignIn::NoCli) => (colors.faint, "Not installed".into()),
            Some(SignIn::Unknown(_)) => (colors.error, "Status unknown".into()),
        }
    }
}
