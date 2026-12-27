/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/16 12:25:44.231219
+ Revised: 	2026/12/27 04:09:34.042175
*/

//! The account menu: the optional Orin account, a new chat with Orin, and each agent's sign-in.

use super::entry::{Entry, Item};
use crate::shared::SharedAccess;
use crate::{
    agent_list::provider_id,
    avatar::Avatar,
    controls::{Availability, measured},
    texts::account_menu as texts,
    theme,
    workspace::Workspace,
};
use gpui::{AnyElement, App, Context, Div, FontWeight, Window, div, prelude::*, px, rgb};
use orin_account::{Call, Job};
use orin_agents::{Provider, accounts::SignIn};
use orin_settings::SettingsSection;

const AVATAR_SIZE: f32 = 32.0;
/// The account menu's New chat, beside + New agent's.
pub(crate) const NEW_CHAT_ID: &str = "account-menu-new-chat";
const PROFILE_LINE_GAP: f32 = 2.0;

fn open_accounts(view: &mut Workspace, window: &mut Window, cx: &mut Context<Workspace>) {
    view.open_settings(SettingsSection::Accounts, window, cx)
}

fn sign_out(view: &mut Workspace, _: &mut Window, cx: &mut Context<Workspace>) {
    view.orin_account
        .update(cx, |account, cx| account.start(Job::SignOut, cx));
}

/// Whether someone is signed in to the Orin account.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SignedIn {
    Yes,
    No,
}

/// The menu's avatar's id, which the test driver measures.
const AVATAR_ID: &str = "account-menu-avatar";

/// Who is signed in to Orin, or that nobody is.
fn profile(
    avatar: Avatar<'_>,
    names: Names<'_>,
    controls: &crate::controls::Controls,
) -> AnyElement {
    let avatar = div()
        .relative()
        .child(avatar.into_element())
        .child(measured(AVATAR_ID, Availability::Enabled, controls));
    theme::row()
        .gap_3()
        .px_2()
        .py_2()
        .child(avatar)
        .child(profile_lines(names))
        .into_any_element()
}

/// The names the menu shows: the display name (else the username) and the username, while signed
/// in.
#[derive(Clone, Copy)]
struct Names<'a> {
    shown: Option<&'a str>,
    username: Option<&'a str>,
}

/// The display name with `@username` below it, or "Not signed in" and what an account is for.
fn profile_lines(names: Names<'_>) -> Div {
    let colors = theme::colors();
    let name = div()
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(rgb(colors.text))
        .child(
            names
                .shown
                .map_or_else(|| texts::not_signed_in().to_owned(), str::to_owned),
        );
    let below = match names.username {
        Some(username) => format!("@{username}"),
        None => texts::why_sign_in().to_owned(),
    };
    theme::column()
        .min_w_0()
        .gap(px(PROFILE_LINE_GAP))
        .child(name)
        .child(div().text_color(rgb(colors.muted)).child(below))
}

impl Workspace {
    /// Like VS Code's accounts menu: the Orin account and what to do with it, then the agents'
    /// own sign-ins.
    pub(super) fn account_entries(&self, cx: &App) -> Vec<Entry> {
        let username = self.orin_username(cx);
        let account = self.orin_account.read(cx);
        let names = Names {
            shown: account.shown_name(),
            username: username.as_deref(),
        };
        let avatar = Avatar {
            face: account.face(),
            size: AVATAR_SIZE,
            scale: self.scale_factor,
            busy: account.picture_busy(),
        };
        let mut entries = vec![
            Entry::Custom(profile(avatar, names, &self.menu_controls())),
            Entry::Separator,
        ];
        let signed_in = if username.is_some() {
            SignedIn::Yes
        } else {
            SignedIn::No
        };
        entries.extend(self.orin_items(signed_in, cx));
        let chat = self.new_chat_item(NEW_CHAT_ID, cx);
        entries.extend([Entry::Separator, Entry::Item(chat)]);
        entries.extend([
            Entry::Separator,
            Entry::Label(crate::texts::menus::agents().into()),
        ]);
        entries.extend(
            Provider::ALL
                .into_iter()
                .map(|provider| self.agent_account(provider, cx)),
        );
        entries.extend([Entry::Separator, Entry::Item(self.manage_item(cx))]);
        entries
    }

    /// Who is signed in to the Orin account, as the menu names it.
    fn orin_username(&self, cx: &App) -> Option<String> {
        let flow = self.orin_account.read(cx).flow();
        flow.signed_in()
            .then(|| flow.username().map(str::to_owned))
            .flatten()
    }

    /// Signed out: "Sign in to Orin…"; signed in: "Manage account…" and "Sign out". Each opens
    /// Settings › Accounts, where the card does the rest; Sign out signs out at once.
    fn orin_items(&self, signed_in: SignedIn, cx: &App) -> Vec<Entry> {
        let enabled = !self.closing(cx);
        if signed_in == SignedIn::No {
            let sign_in = Item::new("account-menu-sign-in", texts::sign_in(), open_accounts);
            return vec![Entry::Item(sign_in.enabled(enabled))];
        }
        let manage = Item::new("account-menu-orin", texts::manage(), open_accounts);
        let sign_out = Item::new("account-menu-sign-out", texts::sign_out(), sign_out)
            .enabled(enabled && self.orin_account.read(cx).flow().offers(Call::SignOut));
        vec![Entry::Item(manage.enabled(enabled)), Entry::Item(sign_out)]
    }

    /// Opens the Accounts settings to manage the agents' sign-ins.
    fn manage_item(&self, cx: &App) -> Item {
        Item::new("account-menu-manage", texts::manage_agents(), open_accounts)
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
            None if list.accounts_checking => (colors.faint, texts::checking().into()),
            None => (colors.faint, texts::not_checked().into()),
            Some(SignIn::SignedIn(detail)) => (
                colors.accent,
                detail
                    .as_ref()
                    .map_or_else(|| texts::signed_in().into(), |detail| detail.sentence()),
            ),
            Some(SignIn::SignedOut) => (colors.warning, texts::not_signed_in().into()),
            Some(SignIn::NoCli) => (colors.faint, texts::not_installed().into()),
            Some(SignIn::Unknown(_)) => (colors.error, texts::unknown().into()),
        }
    }
}
