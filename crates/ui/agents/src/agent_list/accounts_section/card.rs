/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/15 21:40:54.385690
+ Revised: 	2026/12/02 16:35:27.272175
*/

//! Settings › Accounts: the agents' list, one row per agent showing its sign-in and offering to
//! start it, the rows split by hairlines in one bordered box.

use super::AccountsSection;
use crate::{
    agent_list::provider_id,
    assets::Icon,
    controls::{Availability, ControlSpec, Emphasis, agent_icon, hint, icon, measured},
    shared::SharedAccess,
    theme,
};
use gpui::{
    AnyElement, App, Context, Div, FontWeight, SharedString, Stateful, div, prelude::*, px, rgb,
};
use orin_agents::{
    Provider,
    accounts::{self, Account, SignIn},
};

/// What a card says about an agent's sign-in: a coloured dot, a few words, and any detail.
struct Status {
    dot: u32,
    text: String,
    detail: Option<String>,
}

impl Status {
    fn new(dot: u32, text: impl Into<String>, detail: Option<String>) -> Self {
        Self {
            dot,
            text: text.into(),
            detail,
        }
    }
}

impl AccountsSection {
    /// Every agent's row, in one bordered box.
    pub(super) fn account_list(&self, cx: &Context<Self>) -> Div {
        let colors = theme::colors();
        theme::column()
            .w_full()
            .rounded(theme::scaled(theme::RADIUS + 2.))
            .border_1()
            .border_color(rgb(colors.border))
            .bg(rgb(colors.panel))
            .children(Provider::ALL.iter().enumerate().map(|(index, provider)| {
                // Each row after the first is split from the one above it by a hairline.
                self.account_card(*provider, cx).when(index > 0, |row| {
                    row.border_t_1().border_color(rgb(colors.border))
                })
            }))
    }

    /// One agent's row: its logo, name and status, and its buttons at the right end.
    fn account_card(&self, provider: Provider, cx: &Context<Self>) -> Stateful<Div> {
        let account = self.agent_list.read(cx).account(provider);
        let missing = account.is_some_and(is_missing);
        let id = format!("account-card-{}", provider_id(provider));
        card_frame(&id)
            .child(icon(agent_icon(provider), theme::colors().text))
            .child(account_summary(provider, self.sign_in_status(provider, cx)))
            .children(missing.then(|| self.install_guide_button(provider, cx)))
            .children(self.sign_out_part(provider, cx))
            .child(self.sign_in_button(provider, &id, cx))
            .child(measured(id, Availability::Enabled, &self.controls))
    }

    fn sign_in_status(&self, provider: Provider, cx: &App) -> Status {
        let colors = theme::colors();
        let list = self.agent_list.read(cx);
        match list.account(provider).map(|account| &account.sign_in) {
            None if list.accounts_checking => Status::new(colors.faint, "Checking…", None),
            None => Status::new(colors.faint, "Not checked yet", None),
            Some(SignIn::SignedIn(detail)) => {
                Status::new(colors.accent, "Signed in", detail.clone())
            }
            Some(SignIn::SignedOut) => Status::new(colors.warning, "Not signed in", None),
            Some(SignIn::NoCli) => Status::new(
                colors.faint,
                format!("The `{}` command is not installed", provider.cli()),
                None,
            ),
            Some(SignIn::Unknown(reason)) => {
                Status::new(colors.error, "Status unknown", Some(reason.clone()))
            }
        }
    }

    fn install_guide_button(&self, provider: Provider, cx: &Context<Self>) -> AnyElement {
        ControlSpec::new(
            format!("agent-install-{}", provider_id(provider)),
            &self.controls,
            cx,
        )
        .tooltip(format!(
            "Open the {} installation guide in your browser",
            provider.label()
        ))
        // A double click must not open two browser tabs.
        .single_press()
        .icon_text(Icon::Guide, "Install guide", move |_, _, cx| {
            cx.open_url(provider.setup_url())
        })
    }

    /// **Sign in**, wrapped so its tooltip shows even while the button is disabled.
    fn sign_in_button(&self, provider: Provider, card: &str, cx: &Context<Self>) -> Stateful<Div> {
        let account = self.agent_list.read(cx).account(provider);
        let sign_in = account.map(|account| &account.sign_in);
        let installed = account.is_some_and(|account| account.cli.is_some());
        let button = ControlSpec::new(
            format!("account-sign-in-{}", provider_id(provider)),
            &self.controls,
            cx,
        )
        .enabled(installed && self.project_open && !self.closing(cx))
        .emphasis(sign_in_emphasis(sign_in))
        .text(sign_in_label(sign_in), move |view, _, cx| {
            view.sign_in(provider, cx)
        });
        div()
            .id(SharedString::from(format!("{card}-sign-in-hint")))
            .tooltip(hint(self.sign_in_tooltip(provider, account)))
            .child(button)
    }

    /// What pressing **Sign in** would do, or what stands in its way.
    fn sign_in_tooltip(&self, provider: Provider, account: Option<&Account>) -> String {
        if !self.project_open {
            return "Open a project first: the sign-in runs in the terminal".to_owned();
        }
        sign_in_hint(provider, account)
    }
}

/// Whether the agent's tool was looked for and isn't installed.
pub(super) fn is_missing(account: &Account) -> bool {
    account.sign_in == SignIn::NoCli
}

/// What pressing **Sign in** would do with a project open. An agent that wasn't checked yet may
/// well be installed.
pub(super) fn sign_in_hint(provider: Provider, account: Option<&Account>) -> String {
    let Some(account) = account else {
        return "Its command hasn't been looked for yet: choose Check again".to_owned();
    };
    let Some(cli) = account.cli.as_deref() else {
        return no_command_hint(provider, account);
    };
    accounts::sign_in_command_line(provider, cli).map_or_else(
        || "Its path contains %, so run its sign-in yourself in the terminal".to_owned(),
        |line| format!("Run `{line}` in the terminal"),
    )
}

/// Why an agent whose command wasn't found can't be signed in to.
fn no_command_hint(provider: Provider, account: &Account) -> String {
    if is_missing(account) {
        return format!("Install the `{}` command to sign in", provider.cli());
    }
    "Its command couldn't be looked for: choose Check again".to_owned()
}

/// An agent's row in the list, identified by `id`.
fn card_frame(id: &str) -> Stateful<Div> {
    theme::row()
        .id(SharedString::from(id.to_owned()))
        .relative()
        .gap_3()
        .px_4()
        .py_3()
}

/// A signed-out agent is the one to sign in, so its button is the primary action.
fn sign_in_emphasis(sign_in: Option<&SignIn>) -> Emphasis {
    if matches!(sign_in, Some(SignIn::SignedOut)) {
        Emphasis::Primary
    } else {
        Emphasis::Normal
    }
}

fn sign_in_label(sign_in: Option<&SignIn>) -> &'static str {
    if matches!(sign_in, Some(SignIn::SignedIn(_))) {
        "Sign in again"
    } else {
        "Sign in"
    }
}

/// The agent's name above its status. Single lines that clip rather than wrap, so a card never
/// grows taller than two lines.
fn account_summary(provider: Provider, status: Status) -> Div {
    theme::column()
        .flex_1()
        .gap(px(2.))
        .whitespace_nowrap()
        .overflow_hidden()
        .child(
            div()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(theme::colors().text))
                .child(provider.label()),
        )
        .child(status_line(status))
}

fn status_line(status: Status) -> Div {
    let colors = theme::colors();
    theme::row()
        .gap_2()
        .text_size(theme::scaled(theme::SMALL_TEXT))
        .text_color(rgb(colors.soft_text))
        .child(
            div()
                .size(theme::scaled(7.))
                .rounded_full()
                .flex_shrink_0()
                .bg(rgb(status.dot)),
        )
        .child(div().flex_shrink_0().child(status.text))
        .children(
            status
                .detail
                .map(|detail| theme::clipped(detail).text_color(rgb(colors.muted))),
        )
}

#[cfg(test)]
mod tests {
    use super::{Emphasis, SignIn, sign_in_emphasis, sign_in_label};

    #[test]
    fn unit_only_a_signed_out_agent_asks_for_its_sign_in_first() {
        assert!(matches!(
            sign_in_emphasis(Some(&SignIn::SignedOut)),
            Emphasis::Primary
        ));
        assert!(matches!(
            sign_in_emphasis(Some(&SignIn::SignedIn(None))),
            Emphasis::Normal
        ));
        assert!(matches!(
            sign_in_emphasis(Some(&SignIn::NoCli)),
            Emphasis::Normal
        ));
        assert!(matches!(sign_in_emphasis(None), Emphasis::Normal));
    }

    #[test]
    fn unit_a_signed_in_agent_offers_to_sign_in_again() {
        assert_eq!(
            sign_in_label(Some(&SignIn::SignedIn(None))),
            "Sign in again"
        );
        assert_eq!(sign_in_label(Some(&SignIn::SignedOut)), "Sign in");
        assert_eq!(sign_in_label(None), "Sign in");
    }
}
