/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/17 12:23:29.990318
+ Revised: 	2026/12/27 04:09:40.489783
*/

//! Settings › Updates: the running version, the automatic check, and the last check's result.
//!
//! A view of its own over the [`UpdateBar`], which the Settings page shows as the section; its
//! settings are spaced as the page spaces its own.

use super::auto_check::{AutoCheckState, automatic_checks_setting};
use super::{
    CheckKind, UpdateBar,
    banner::{InstallActions, InstallButton, install_button},
};
use crate::{
    assets::Icon,
    controls::{ControlSpec, Controls},
    shared::{Shared, SharedAccess},
    texts::{messages, section as texts},
    theme,
    widgets::{setting, version_setting},
};
use gpui::{AnyElement, App, Context, Div, Entity, Window, div, prelude::*, rgb};
use orin_update::{check::UpdateStatus, target::release_target};

pub struct UpdatesSection {
    bar: Entity<UpdateBar>,
    shared: Entity<Shared>,
    controls: Controls,
}

impl SharedAccess for UpdatesSection {
    fn shared(&self) -> &Entity<Shared> {
        &self.shared
    }
}

impl Render for UpdatesSection {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let state = AutoCheckState {
            automatic: self.settings(cx).updates.check_automatically,
            closing: self.closing(cx),
        };
        let automatic = automatic_checks_setting(state, &self.controls, cx, |view, cx| {
            view.bar.update(cx, UpdateBar::toggle_update_checks)
        });
        let status = setting(
            texts::status(),
            texts::status_help(),
            self.update_status(cx),
        );
        theme::column()
            .w_full()
            .gap_5()
            .child(version_setting(env!("CARGO_PKG_VERSION")))
            .child(automatic)
            .child(status)
    }
}

impl UpdatesSection {
    pub fn new(bar: Entity<UpdateBar>, cx: &mut Context<Self>) -> Self {
        cx.observe(&bar, |_, _, cx| cx.notify()).detach();
        let (shared, controls) = {
            let bar = bar.read(cx);
            (bar.shared.clone(), bar.controls.clone())
        };
        Self {
            bar,
            shared,
            controls,
        }
    }

    /// What the last check found, above the actions that follow from it.
    fn update_status(&self, cx: &Context<Self>) -> AnyElement {
        theme::column()
            .gap_2()
            .child(
                div()
                    .id("update-status")
                    .w_full()
                    .whitespace_normal()
                    .text_color(rgb(theme::colors().soft_text))
                    .child(self.bar.read(cx).update_status_text(cx)),
            )
            .child(self.update_actions(cx))
            .into_any_element()
    }

    /// **Check now**, then **Update and restart** and **Stop skipping** when they apply.
    fn update_actions(&self, cx: &Context<Self>) -> Div {
        let state = &self.bar.read(cx).state;
        let available = matches!(state.status, Some(UpdateStatus::Available { .. }));
        let installable = available || state.downloading.is_some();
        let skipped = self.settings(cx).updates.skipped_version.as_ref();
        theme::row()
            .gap_2()
            .child(self.check_now_button(cx))
            .children(installable.then(|| self.install_button(cx)))
            .children(skipped.map(|skipped| {
                ControlSpec::new("update-unskip", &self.controls, cx)
                    .single_press()
                    .enabled(self.can_check_for_updates(cx))
                    .tooltip(texts::stop_skipping_help())
                    .text(texts::stop_skipping(skipped), |view, _, cx| {
                        view.bar.update(cx, UpdateBar::unskip_update)
                    })
            }))
    }

    fn check_now_button(&self, cx: &Context<Self>) -> AnyElement {
        let label = if self.bar.read(cx).state.checking {
            messages::checking()
        } else {
            texts::check_now()
        };
        ControlSpec::new("update-check-now", &self.controls, cx)
            .enabled(self.can_check_for_updates(cx))
            .tooltip(texts::check_now_help())
            .icon_text(Icon::Refresh, label, |view, _, cx| {
                view.bar
                    .update(cx, |bar, cx| bar.check_for_updates(CheckKind::Manual, cx))
            })
    }

    fn install_button(&self, cx: &Context<Self>) -> AnyElement {
        let button = InstallButton {
            state: &self.bar.read(cx).state,
            closing: self.closing(cx),
            controls: &self.controls,
        };
        install_button(
            button,
            cx,
            InstallActions {
                install: |view: &mut Self, cx: &mut Context<Self>| {
                    view.bar.update(cx, UpdateBar::install_update)
                },
                cancel: |view: &mut Self, cx: &mut Context<Self>| {
                    view.bar.update(cx, UpdateBar::cancel_update)
                },
            },
        )
    }

    /// Whether a check can start: this is a released build with no check or install under way.
    fn can_check_for_updates(&self, cx: &App) -> bool {
        let state = &self.bar.read(cx).state;
        let busy = state.downloading.is_some() || state.installed.is_some();
        release_target().is_some() && !state.checking && !busy && !self.closing(cx)
    }
}
