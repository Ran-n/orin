/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/30 03:59:36.334422
+ Revised: 	2026/12/02 16:35:26.589773
*/

//! The card's sync row: the "Sync preferences" checkbox with what it carries under its label, and
//! under that where the sync is ("Synced 5 min ago", "Waiting for a connection", or why it failed,
//! with Retry) and the notice after the first sync with "Keep this computer's instead".

use super::super::{OrinAccountSection, frame::small};
use crate::{controls::checkbox_with_help, orin_account::OrinAccount, shared::SharedAccess, theme};
use gpui::{AnyElement, Context, Div, div, prelude::*};
use orin_account::{SyncNotice, SyncStatus};
use std::time::{Duration, Instant};

pub const SYNC_SWITCH: &str = "orin-account-sync";
const EXPLAINED: &str = "Your theme, text size, layout, agent options and settings, update checks and changed \
    shortcuts follow your account to every computer. Projects, paths, fonts and window places \
    stay here.";
const APPLIED: &str = "Your account's preferences were applied.";
const PAUSED: &str = "Update Orin to sync: your account's preferences come from a newer version.";

impl OrinAccountSection {
    pub(in crate::section) fn sync_row(&self, cx: &Context<Self>) -> Div {
        let on = self.settings(cx).account.sync;
        let checkbox =
            self.button(SYNC_SWITCH, cx)
                .checkbox(on, "Sync preferences", |view, _, cx| {
                    view.account.update(cx, OrinAccount::toggle_sync)
                });
        let mut below = vec![self.sync_status(cx).into_any_element()];
        below.extend(self.sync_notice(cx));
        checkbox_with_help(checkbox, EXPLAINED, below)
    }

    /// Where the sync is, with Retry when it failed.
    fn sync_status(&self, cx: &Context<Self>) -> Div {
        let account = self.account(cx);
        let colors = theme::colors();
        let (text, color) = match account.syncer().status() {
            SyncStatus::Off => ("Sync is off on this computer.".to_owned(), colors.soft_text),
            SyncStatus::NotYet => ("Not synced yet.".to_owned(), colors.soft_text),
            SyncStatus::Busy => ("Syncing…".to_owned(), colors.soft_text),
            SyncStatus::Synced => {
                let at = account.syncer().synced_at();
                (
                    synced_ago(at, crate::orin_account::now(cx)),
                    colors.soft_text,
                )
            }
            SyncStatus::Offline => ("Waiting for a connection.".to_owned(), colors.warning),
            SyncStatus::Failed(error) => (error.sentence(), colors.error),
            SyncStatus::Paused => (PAUSED.to_owned(), colors.warning),
        };
        let failed = matches!(
            account.syncer().status(),
            SyncStatus::Failed(_) | SyncStatus::Offline
        );
        let retry = failed.then(|| {
            self.button("orin-account-sync-retry", cx)
                .single_press()
                .text("Retry", |view, _, cx| {
                    view.account.update(cx, OrinAccount::retry_sync)
                })
        });
        theme::row()
            .gap_2()
            .child(
                div()
                    .id("orin-account-sync-status")
                    .flex_1()
                    .min_w_0()
                    .child(small(text, color)),
            )
            .children(retry)
    }

    /// After the first sync: the account's preferences replaced this computer's.
    fn sync_notice(&self, cx: &Context<Self>) -> Option<AnyElement> {
        let account = self.account(cx);
        let SyncNotice::Applied = account.syncer().notice(self.settings(cx))?;
        let keep = self
            .button("orin-account-sync-keep", cx)
            .single_press()
            .text("Keep this computer's instead", |view, _, cx| {
                view.account.update(cx, OrinAccount::keep_this_computers)
            });
        let dismiss = self
            .button("orin-account-sync-dismiss", cx)
            .text("Dismiss", |view, _, cx| {
                view.account.update(cx, OrinAccount::dismiss_sync)
            });
        Some(
            theme::row()
                .flex_wrap()
                .gap_2()
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .child(small(APPLIED, theme::colors().text)),
                )
                .child(keep)
                .child(dismiss)
                .into_any_element(),
        )
    }
}

/// "Synced just now", "Synced 5 min ago", "Synced 2 h ago".
pub fn synced_ago(at: Option<Instant>, now: Instant) -> String {
    let Some(at) = at else {
        return "Not synced yet.".into();
    };
    words_for(now.saturating_duration_since(at))
}

fn words_for(elapsed: Duration) -> String {
    let minutes = elapsed.as_secs() / 60;
    match minutes {
        0 => "Synced just now.".into(),
        1..=59 => format!("Synced {minutes} min ago."),
        _ => format!("Synced {} h ago.", minutes / 60),
    }
}

#[cfg(test)]
mod tests {
    use super::words_for;
    use std::time::Duration;

    #[test]
    fn unit_the_last_sync_is_said_in_minutes_then_hours() {
        assert_eq!(words_for(Duration::from_secs(30)), "Synced just now.");
        assert_eq!(
            words_for(Duration::from_secs(5 * 60 + 10)),
            "Synced 5 min ago."
        );
        assert_eq!(words_for(Duration::from_secs(3 * 3600)), "Synced 3 h ago.");
    }
}
