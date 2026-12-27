/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/17 12:23:29.784750
+ Revised: 	2026/12/27 04:09:37.513909
*/

//! The update banner under the title bar: an offered release, its download, or the installed
//! version waiting for a restart. Styled like the error banner, in the accent colours.

use super::{UpdateBar, UpdateState};
use crate::{
    assets::Icon,
    controls::{ControlSpec, Controls, Emphasis, icon},
    shared::SharedAccess,
    texts::banner as texts,
    theme,
    widgets::{banner, banner_text},
};
use gpui::{AnyElement, Context, Window, div, prelude::*};
use orin_i18n::common;
use orin_update::check::UpdateStatus;
use std::fmt::Display;

impl Render for UpdateBar {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let Some(parts) = self.visible().then(|| self.parts(cx)).flatten() else {
            return div().into_any_element();
        };
        let colors = theme::colors();
        banner(colors.added_surface, colors.text)
            .id("update-banner")
            .child(icon(Icon::Refresh, colors.accent))
            .children(parts)
            .into_any_element()
    }
}

impl UpdateBar {
    /// The message and buttons for the update's state; `None` when nothing is on offer.
    fn parts(&self, cx: &Context<Self>) -> Option<Vec<AnyElement>> {
        if let Some((version, _)) = &self.state.installed {
            return Some(self.installed_parts(version, cx));
        }
        if let Some(downloading) = &self.state.downloading {
            let progress = banner_text(Self::download_text(downloading));
            return Some(vec![progress, self.install_button(cx)]);
        }
        let version = self.state.status.as_ref().and_then(UpdateStatus::offered)?;
        Some(self.offered_parts(version, cx))
    }

    fn installed_parts(&self, version: &impl Display, cx: &Context<Self>) -> Vec<AnyElement> {
        let message = if self.state.relaunch_after_quit.is_some() {
            texts::installed_starts_on_close(version)
        } else {
            texts::installed_starts_next_time(version)
        };
        let restart = ControlSpec::new("update-restart", &self.controls, cx)
            .single_press()
            .enabled(!self.closing(cx))
            .emphasis(Emphasis::Primary)
            .text(texts::restart_now(), |bar, _, cx| {
                bar.restart_into_update(cx)
            });
        vec![banner_text(message), restart]
    }

    fn offered_parts(&self, version: &impl Display, cx: &Context<Self>) -> Vec<AnyElement> {
        // Skipping takes the banner away: the rest of a double click must not act on what follows.
        let skip = ControlSpec::new("update-skip", &self.controls, cx)
            .single_press()
            .enabled(!self.closing(cx))
            .text(texts::skip(), |bar, _, cx| bar.skip_update(cx));
        let dismiss = ControlSpec::new("update-dismiss", &self.controls, cx)
            .single_press()
            .tooltip(texts::hide())
            .icon(Icon::Close, |bar, _, cx| bar.dismiss_update(cx));
        let message = banner_text(texts::available(version));
        vec![message, self.install_button(cx), skip, dismiss]
    }

    fn install_button(&self, cx: &Context<Self>) -> AnyElement {
        let button = InstallButton {
            state: &self.state,
            closing: self.closing(cx),
            controls: &self.controls,
        };
        install_button(
            button,
            cx,
            InstallActions {
                install: |bar: &mut Self, cx: &mut Context<Self>| bar.install_update(cx),
                cancel: |bar: &mut Self, cx: &mut Context<Self>| bar.cancel_update(cx),
            },
        )
    }
}

/// What **Update and restart** and **Cancel** do in the view that shows them.
pub(super) struct InstallActions<I, C> {
    pub install: I,
    pub cancel: C,
}

/// What the install button is drawn from: the update's state, whether the window is closing,
/// and where the test driver finds the button.
#[derive(Clone, Copy)]
pub(super) struct InstallButton<'a> {
    pub state: &'a UpdateState,
    pub closing: bool,
    pub controls: &'a Controls,
}

/// **Update and restart**, shared by the banner and Settings › Updates; **Cancel** while
/// downloading.
pub(super) fn install_button<T, I, C>(
    button: InstallButton<'_>,
    cx: &Context<T>,
    actions: InstallActions<I, C>,
) -> AnyElement
where
    T: 'static,
    I: Fn(&mut T, &mut Context<T>) + 'static,
    C: Fn(&mut T, &mut Context<T>) + 'static,
{
    if button.state.downloading.is_some() {
        return cancel_button(button, cx, actions.cancel);
    }
    update_button(button, cx, actions.install)
}

/// **Cancel** while the download runs, in the place of **Update and restart**; dimmed once the cancel has been asked for, and once the
/// program is being replaced, when stopping would promise more than it can do.
fn cancel_button<T, C>(button: InstallButton<'_>, cx: &Context<T>, cancel: C) -> AnyElement
where
    T: 'static,
    C: Fn(&mut T, &mut Context<T>) + 'static,
{
    ControlSpec::new("update-cancel", button.controls, cx)
        .single_press()
        .enabled(button.state.cancel.possible() && !button.closing)
        .tooltip(texts::stop_download())
        .text(common::cancel(), move |view, _, cx| cancel(view, cx))
}

/// **Update and restart**, enabled until an update is installed.
fn update_button<T, I>(button: InstallButton<'_>, cx: &Context<T>, install: I) -> AnyElement
where
    T: 'static,
    I: Fn(&mut T, &mut Context<T>) + 'static,
{
    ControlSpec::new("update-install", button.controls, cx)
        .single_press()
        .enabled(button.state.installed.is_none() && !button.closing)
        .emphasis(Emphasis::Primary)
        .tooltip(texts::update_help())
        .text(texts::update(), move |view, _, cx| install(view, cx))
}
