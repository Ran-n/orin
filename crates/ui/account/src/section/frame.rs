/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/29 23:28:01.011809
+ Revised: 	2026/12/02 16:35:26.456750
*/

//! The section around every state: its heading, the card's box, the rows the card is made of
//! (each split from the one above by a hairline), and the sentence about the last request.

use crate::{orin_account::OrinAccount, theme, widgets::section_heading};
use gpui::{AnyElement, Div, FontWeight, SharedString, Stateful, div, prelude::*, rgb};
use orin_account::{AccountError, Notice, Phase};

/// The card's id, which the test driver measures.
pub const CARD: &str = "orin-account-card";

/// What the Orin account heading says under its name.
const ABOUT: &str =
    "Optional. It carries your profile and preferences to every computer you sign in on.";

/// The card's box: bordered and filled like the agents' list, its rows in a column.
pub fn card() -> Stateful<Div> {
    let colors = theme::colors();
    theme::column()
        .id(SharedString::from(CARD))
        .relative()
        .w_full()
        .rounded(theme::scaled(theme::RADIUS + 2.))
        .border_1()
        .border_color(rgb(colors.border))
        .bg(rgb(colors.panel))
}

/// "Orin account" and what it is for, above the card.
pub fn heading() -> Div {
    section_heading("Orin account", ABOUT, None)
}

/// The card's `parts`, each a row with the card's padding, every one after the first split from
/// the one above it by a hairline.
pub fn rows(parts: Vec<AnyElement>) -> impl Iterator<Item = Div> {
    let border = theme::colors().border;
    parts.into_iter().enumerate().map(move |(index, part)| {
        div()
            .w_full()
            .px_4()
            .py_4()
            .when(index > 0, |row| row.border_t_1().border_color(rgb(border)))
            .child(part)
    })
}

/// A row's name, such as "Signed-in devices", in the interface's text size.
pub fn row_title(text: &'static str) -> Div {
    div()
        .flex_1()
        .min_w_0()
        .text_size(theme::scaled(theme::TEXT_SIZE))
        .text_color(rgb(theme::colors().text))
        .child(text)
}

/// A field's name above its box, small and in bold.
pub fn field_label(text: &'static str) -> Div {
    div()
        .font_weight(FontWeight::SEMIBOLD)
        .text_size(theme::scaled(theme::SMALL_TEXT))
        .text_color(rgb(theme::colors().text))
        .child(text)
}

/// The last request's sentence under the last row: in the danger colour for a failure, the
/// warning one for a sign-in that ended. Not while signed in but unreachable because the service couldn't be
/// reached: the card's body says that already.
pub fn notice(account: &OrinAccount) -> Option<Div> {
    let flow = account.flow();
    let notice = flow
        .notice()
        .filter(|notice| !said_by_the_body(flow.phase(), notice))?;
    let colors = theme::colors();
    let color = match notice {
        Notice::Failed { .. } => colors.error,
        Notice::SignedOutElsewhere | Notice::NotKept => colors.warning,
    };
    Some(div().px_4().pb_4().child(small(notice.sentence(), color)))
}

/// Whether the body of the card in `phase` already says what `notice` would.
pub fn said_by_the_body(phase: Phase, notice: &Notice) -> bool {
    phase == Phase::Unreachable
        && matches!(
            notice,
            Notice::Failed {
                error: AccountError::Unreachable(_),
                ..
            }
        )
}

/// Small text in `color`, wrapping.
pub fn small(text: impl Into<SharedString>, color: u32) -> Div {
    div()
        .w_full()
        .whitespace_normal()
        .text_size(theme::scaled(theme::SMALL_TEXT))
        .text_color(rgb(color))
        .child(text.into())
}
