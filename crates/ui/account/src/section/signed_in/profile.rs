/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/30 03:59:36.259511
+ Revised: 	2026/12/27 04:09:27.807034
*/

//! The profile row at the top of the signed-in card: the avatar (56 px, a picture dropped on it is
//! taken as chosen); beside it the display name edited in place (Enter or leaving the field saves,
//! Esc puts it back), `@username`, Choose picture… and Remove picture, and what became of the last
//! change, with Retry; and Sign out at the row's right end.

use super::super::{
    OrinAccountSection,
    fields::{Labelled, set_text, text},
    frame::small,
};
use crate::{
    avatar::Avatar,
    controls::{Availability, measured},
    orin_account::OrinAccount,
    texts::profile as texts,
    theme,
};
use gpui::{Context, Div, ExternalPaths, Window, div, prelude::*, px, rgb};
use orin_account::profile::{ProfileNotice, display_name_problem};

/// The card's avatar, at the default text size.
pub const CARD_AVATAR: f32 = 56.0;
/// The name and picture column keeps at least this much room before Sign out goes under it.
const PROFILE_ROOM: f32 = 240.0;
/// The avatar's id, which the test driver measures and drops on.
pub const AVATAR_ID: &str = "orin-account-avatar";

impl OrinAccountSection {
    pub(in crate::section) fn profile_row(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        self.keep_name_field(window, cx);
        let profile = theme::column()
            .flex_1()
            .min_w(px(PROFILE_ROOM))
            .gap_2()
            .child(self.name_field(cx))
            .child(self.picture_buttons(cx))
            .children(self.profile_notice(cx));
        theme::row()
            .flex_wrap()
            .items_start()
            .gap_4()
            .child(self.avatar(window, cx))
            .child(profile)
            .child(self.sign_out_button(cx))
    }

    fn avatar(&self, window: &Window, cx: &Context<Self>) -> impl IntoElement {
        let account = self.account(cx);
        let avatar = Avatar {
            face: account.face(),
            size: CARD_AVATAR,
            scale: window.scale_factor(),
            busy: account.picture_busy(),
        };
        let accent = theme::colors().accent;
        div()
            .id(AVATAR_ID)
            .relative()
            .flex_shrink_0()
            .rounded_full()
            .child(avatar.into_element())
            .child(measured(AVATAR_ID, Availability::Enabled, &self.controls))
            .drag_over::<ExternalPaths>(move |style, _, _, _| {
                style.border_2().border_color(rgb(accent))
            })
            .on_drop(cx.listener(|view, paths: &ExternalPaths, _, cx| {
                if let Some(path) = paths.paths().first().cloned() {
                    view.account
                        .update(cx, |account, cx| account.take_picture(path, cx));
                }
            }))
    }

    fn name_field(&self, cx: &Context<Self>) -> Div {
        let typed = text(&self.fields.display_name, cx);
        let username = self.account(cx).flow().username().unwrap_or_default();
        theme::column()
            .gap_1()
            .child(
                Labelled {
                    label: texts::display_name(),
                    field: self.fields.display_name.clone(),
                    eye: None,
                    hint: display_name_problem(&typed),
                }
                .into_element(),
            )
            .child(small(format!("@{username}"), theme::colors().muted))
    }

    fn picture_buttons(&self, cx: &Context<Self>) -> Div {
        let account = self.account(cx);
        let free = self.idle(cx) && account.profile().busy().is_none();
        let shown = account.profile().picture().is_some();
        let choose = self
            .button("orin-account-choose-picture", cx)
            .enabled(free)
            .tooltip(texts::choose_picture_help())
            .text(texts::choose_picture(), |view, _, cx| {
                view.account.update(cx, OrinAccount::choose_picture)
            });
        let remove = self
            .button("orin-account-remove-picture", cx)
            .enabled(free && shown)
            .single_press()
            .text(texts::remove_picture(), |view, _, cx| {
                view.account.update(cx, OrinAccount::remove_picture)
            });
        theme::row().flex_wrap().gap_2().child(choose).child(remove)
    }

    /// What became of the last change, with Retry when it can be sent again.
    fn profile_notice(&self, cx: &Context<Self>) -> Option<Div> {
        let profile = self.account(cx).profile();
        let notice = profile.notice()?;
        let colors = theme::colors();
        let color = match notice {
            ProfileNotice::NotCached => colors.warning,
            ProfileNotice::Failed { .. } | ProfileNotice::Picture(_) => colors.error,
        };
        let retry = profile.can_retry().then(|| {
            self.button("orin-account-profile-retry", cx)
                .single_press()
                .text(texts::retry(), |view, _, cx| {
                    view.account.update(cx, OrinAccount::retry_profile)
                })
        });
        Some(
            theme::row()
                .gap_2()
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .child(small(notice.sentence(), color)),
                )
                .children(retry),
        )
    }

    /// Enter or leaving the field: the name is saved when it changed.
    pub(in crate::section) fn save_name(&mut self, cx: &mut Context<Self>) {
        let typed = text(&self.fields.display_name, cx);
        self.account
            .update(cx, |account, cx| account.rename(&typed, cx));
    }

    /// Esc in the field: the saved name comes back.
    pub(in crate::section) fn put_name_back(&mut self, cx: &mut Context<Self>) {
        let saved = self.account(cx).profile().display_name().map(str::to_owned);
        set_text(
            &self.fields.display_name,
            saved.as_deref().unwrap_or_default(),
            cx,
        );
        self.name_shown = saved;
    }

    /// The field shows the account's name while it isn't being edited, and saves when it is left.
    fn keep_name_field(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.fields.name_placeholder(cx);
        let focus = self.fields.display_name.read(cx).focus.clone();
        if self.name_blur.is_none() {
            let blur = cx.on_blur(&focus, window, |section, _, cx| section.save_name(cx));
            self.name_blur = Some(blur);
        }
        let saved = self.account(cx).profile().display_name().map(str::to_owned);
        if !focus.is_focused(window) && self.name_shown != saved {
            set_text(
                &self.fields.display_name,
                saved.as_deref().unwrap_or_default(),
                cx,
            );
            self.name_shown = saved;
        }
    }

    /// Whether the display name field has the keyboard.
    pub(in crate::section) fn editing_name(&self, window: &Window, cx: &Context<Self>) -> bool {
        self.fields.display_name.read(cx).focus.is_focused(window)
    }
}
